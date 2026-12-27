//! Composite the desktop in premultiplied BGRA. Only the settings and menu use egui meshes.
use crate::motion::Frame;
use tiny_skia::{
    FilterQuality, LineCap, Paint, PathBuilder, Pixmap, PixmapMut, PixmapPaint, Stroke, Transform,
};
const ART: &[&[u8]] = include!(concat!(env!("OUT_DIR"), "/sprites.rs"));
#[derive(Default)]
pub struct Scene {
    sprites: [Option<Pixmap>; ART.len()],
    scale: f32,
}

fn scaled_sprite(id: usize, scale: f32) -> Pixmap {
    let original = Pixmap::decode_png(ART[id]).expect("built-in sprite");
    let w = (original.width() as f32 * scale * 0.5).round().max(1.) as u32;
    let h = (original.height() as f32 * scale * 0.5).round().max(1.) as u32;
    let mut scaled = Pixmap::new(w, h).expect("sprite dimensions fit the window");
    scaled.draw_pixmap(
        0,
        0,
        original.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        },
        Transform::from_scale(
            w as f32 / original.width() as f32,
            h as f32 / original.height() as f32,
        ),
        None,
    );
    for px in scaled.data_mut().as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    scaled
}

fn blend(dst: &mut [u8; 4], src: &[u8; 4]) {
    match src[3] {
        0 => {}
        255 => *dst = *src,
        alpha => {
            let weight = 255 - u16::from(alpha);
            for (d, &s) in dst.iter_mut().zip(src) {
                *d = s + ((u16::from(*d) * weight + 127) / 255) as u8;
            }
        }
    }
}

fn blit(dst: &mut [[u8; 4]], stride: usize, p: &Pixmap, x: usize, y: usize, flip: bool) {
    let width = p.width() as usize;
    let src: &[[u8; 4]] = bytemuck::cast_slice(p.data());
    for (line, row) in dst
        .chunks_exact_mut(stride)
        .skip(y)
        .zip(src.chunks_exact(width))
    {
        let target = line[x.min(stride)..].iter_mut();
        if flip {
            for (a, b) in target.zip(row.iter().rev()) {
                blend(a, b);
            }
        } else {
            for (a, b) in target.zip(row) {
                blend(a, b);
            }
        }
    }
}
impl Scene {
    pub fn draw(
        &mut self,
        pixels: &mut [[u8; 4]],
        w: u32,
        h: u32,
        frame: &Frame,
        bg: Option<[u8; 3]>,
    ) {
        pixels.fill(bg.map_or([0; 4], |[r, g, b]| [b, g, r, 255]));
        let scale = (w as f32 / 800.).min(h as f32 / 480.);
        let ox = (w as f32 - 800. * scale) / 2.;
        let oy = (h as f32 - 480. * scale) / 2.;
        if self.scale != scale {
            self.sprites = Default::default();
            self.scale = scale;
        }
        for &(id, x, y, flip) in frame {
            let x = ox + x as f32 * scale;
            let y = oy + y as f32 * scale;
            if id == 12 {
                let mut canvas = PixmapMut::from_bytes(bytemuck::cast_slice_mut(pixels), w, h)
                    .expect("valid window size");
                let mut line = PathBuilder::new();
                line.move_to(
                    ox + if flip { 506. } else { 294. } * scale,
                    oy + 263. * scale,
                );
                line.line_to(x, y);
                if let Some(path) = line.finish() {
                    for (width, r, g, b) in [(59., 41, 25, 45), (44., 255, 248, 236)] {
                        let mut paint = Paint::default();
                        paint.set_color_rgba8(b, g, r, 255);
                        let stroke = Stroke {
                            width: width * scale,
                            line_cap: LineCap::Round,
                            ..Default::default()
                        };
                        canvas.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                    }
                }
                continue;
            }
            // A frame uses one deck. Do not retain the inactive controller after a switch.
            match id {
                3 => self.sprites[16] = None,
                16 => self.sprites[3] = None,
                _ => {}
            }
            let p = self.sprites[id].get_or_insert_with(|| scaled_sprite(id, scale));
            blit(
                pixels,
                w as usize,
                p,
                x.round() as usize,
                y.round() as usize,
                flip,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transparent_and_solid_bgra_survive_resize_and_flip() {
        let mut scene = Scene::default();
        let mut frame = Frame::new();
        frame.push((0, 130, 4, false));
        for (w, h) in [(720, 432), (1600, 960), (400, 240)] {
            let mut pixels = vec![[0; 4]; (w * h) as usize];
            scene.draw(&mut pixels, w, h, &frame, None);
            assert_eq!(pixels[0], [0; 4]);
            let face = pixels[(w * h / 3 + w / 2) as usize];
            assert_eq!(face[3], 255);
            frame[0].3 = true;
            scene.draw(&mut pixels, w, h, &frame, Some([24, 116, 167]));
            assert_eq!(pixels[0], [167, 116, 24, 255]);
            assert_eq!(pixels[(w * h / 3 + w / 2) as usize][3], 255);
            assert_eq!(scene.sprites.iter().flatten().count(), 1);
            frame[0].3 = false;
        }
    }
    #[test]
    fn cached_art_stays_below_two_mib_at_default_size() {
        let mut scene = Scene::default();
        let mut pixels = vec![[0; 4]; 720 * 432];
        let frame: Frame = (0..ART.len()).map(|i| (i, 0, 0, false)).collect();
        scene.draw(&mut pixels, 720, 432, &frame, None);
        let bytes: usize = scene.sprites.iter().flatten().map(|p| p.data().len()).sum();
        assert!(bytes < 2 * 1024 * 1024, "cached sprite bytes: {bytes}");
    }
}
