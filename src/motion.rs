use crate::layout::Layout;
use serde::{Deserialize, Serialize};
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub buttons: [u16; 9],
    pub axis: Option<usize>,
    pub threshold: u16,
    pub reverse: bool,
    pub spring: bool,
    pub gain: f32,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            buttons: [0, 1, 2, 3, 4, 5, 6, u16::MAX, u16::MAX],
            axis: Some(0),
            threshold: 64,
            reverse: false,
            spring: false,
            gain: 1.0,
        }
    }
}
#[derive(Default)]
pub struct Motion {
    pub layout: Layout,
    prev: Option<i16>,
    until: [f64; 7],
    scratch_until: f64,
    dir: i8,
    angle: f32,
    last: f64,
    paws: [f32; 2],
    down: [bool; 7],
    hits: [f64; 7],
}
// 2 tails, face, eyes, deck, marker, 7 lanes, 4 arms/hands, 7 LEDs and up to 7 sparks.
pub type Frame = arrayvec::ArrayVec<(usize, i32, i32, bool), 31>;
impl Motion {
    fn draw_keys(&mut self, f: &mut Frame, lit: &[bool; 7], t: f64, dt: f32, bob: i32) {
        let count = self.layout.lanes();
        let jam = self.layout == Layout::O2Jam;
        f.push((16, 32, 268, false));
        // The player faces the viewer. Her leftmost key is at screen right.
        let x = |i: usize| {
            let offset = count as i32 - 1 - 2 * i as i32;
            400 + offset * 44 + if jam { offset.signum() * 36 } else { 0 }
        };
        let wide = |i: usize| jam && i == 3;
        for (i, &active) in lit.iter().take(count).enumerate() {
            let key = if wide(i) {
                21
            } else if jam && i % 2 == 1 {
                19
            } else {
                17
            };
            f.push((
                key + usize::from(active),
                x(i) - if wide(i) { 72 } else { 41 },
                if wide(i) {
                    285
                } else if jam {
                    314
                } else {
                    302
                } + 4 * i32::from(active),
                false,
            ));
        }
        let split = count.div_ceil(2);
        let arms = f.len();
        for hand in 0..2 {
            let range = if hand == 1 { 0..split } else { split..count };
            let target = range
                .filter(|&i| lit[i])
                .max_by(|&a, &b| self.hits[a].total_cmp(&self.hits[b]));
            let (tx, ty) = target.map_or((if hand == 0 { 258 } else { 542 }, 282 + bob / 2), |i| {
                (
                    x(i),
                    if wide(i) {
                        347
                    } else if jam {
                        376
                    } else {
                        364
                    },
                )
            });
            let pos = &mut self.paws[hand];
            if *pos == 0. {
                *pos = tx as f32;
            }
            *pos += (tx as f32 - *pos) * (1. - (-dt * 85.).exp());
            f.insert(arms + hand, (12, *pos as i32, ty - 51, hand == 1));
            f.push((9, *pos as i32 - 58, ty - 89, hand == 1));
        }
        for (i, &active) in lit.iter().take(count).enumerate() {
            f.push((
                if active {
                    if jam { 14 + i % 2 } else { 14 }
                } else {
                    13
                },
                x(i) - 21,
                440,
                false,
            ));
            if active && t - self.hits[i] < 0.095 {
                f.push((
                    11,
                    x(i) - 21,
                    if wide(i) {
                        349
                    } else if jam {
                        378
                    } else {
                        366
                    },
                    false,
                ));
            }
        }
    }
    pub fn tick(
        &mut self,
        t: f64,
        buttons: [bool; 9],
        axis: Option<i16>,
        p: &Profile,
        right: bool,
    ) -> Frame {
        let dt = (t - self.last).clamp(0., 0.05) as f32;
        self.last = t;
        let mut spin = if self.layout == Layout::Iidx {
            buttons[8] as i8 - buttons[7] as i8
        } else {
            0
        };
        let mut delta = 0;
        if let Some(v) = axis {
            if p.spring {
                if v.unsigned_abs() > p.threshold {
                    spin = v.signum() as i8;
                }
            } else {
                let d = v.wrapping_sub(*self.prev.get_or_insert(v));
                if d != 0 && d.unsigned_abs() >= p.threshold {
                    delta = d;
                    self.prev = Some(v);
                    spin = d.signum() as i8;
                }
            }
        }
        if spin != 0 {
            self.dir = if p.reverse { -spin } else { spin };
            self.scratch_until = t + 0.115;
            self.angle += self.dir as f32
                * p.gain
                * if delta == 0 {
                    dt * 9.
                } else {
                    delta.unsigned_abs() as f32 * std::f32::consts::TAU / 65536.
                };
            self.angle = self.angle.rem_euclid(std::f32::consts::TAU);
        }
        let scratching = t < self.scratch_until;
        let mut lit = [false; 7];
        for i in 0..self.layout.lanes() {
            if buttons[i] && !self.down[i] {
                self.hits[i] = t;
            }
            self.down[i] = buttons[i];
            if buttons[i] {
                self.until[i] = t + 0.054;
            }
            lit[i] = t < self.until[i];
        }
        let beat = lit.iter().any(|&b| b);
        let bob = ((t * 3.).sin() * 3.) as i32 + if beat { 9 } else { 0 };
        let mut f = Frame::new();
        f.extend([
            (0, 130, 4 + bob, false),
            (if t % 4.3 > 4.16 { 2 } else { 1 }, 300, 138 + bob, false),
        ]);
        if self.layout != Layout::Iidx {
            self.draw_keys(&mut f, &lit, t, dt, bob);
        } else {
            f.push((3, 0, 267, !right));
            // Right means Chen’s right. Looking at her reverses the horizontal axis.
            let cx = if right { 185 } else { 615 };
            f.push((
                8,
                cx + (100. * self.angle.cos()) as i32 - 9,
                347 + (47. * self.angle.sin()) as i32,
                false,
            ));
            let kx = |i: usize| 423 - i as i32 * 53 + if right { 272 } else { 0 };
            for (i, &active) in lit.iter().enumerate() {
                let black = i % 2 == 1;
                f.push((
                    4 + 2 * black as usize + active as usize,
                    kx(i) - 36,
                    (if black { 354 } else { 292 }) + 4 * i32::from(active),
                    false,
                ));
            }
            // A chord lights every switch. Each paw follows its most recent lane.
            for hand in 0..2 {
                let platter = hand != right as usize;
                let lanes = if scratching {
                    0..7
                } else if hand == 1 {
                    0..if right { 4 } else { 3 }
                } else {
                    (if right { 4 } else { 3 })..7
                };
                let target = lanes
                    .filter(|&i| lit[i])
                    .max_by(|&a, &b| self.hits[a].total_cmp(&self.hits[b]));
                let (x, y) = if platter && scratching {
                    (
                        cx + self.dir as i32 * 38,
                        353 + (self.angle.sin() * 11.) as i32,
                    )
                } else if let Some(i) = target {
                    (kx(i), if i % 2 == 1 { 379 } else { 317 })
                } else if platter {
                    (cx + if right { 73 } else { -73 }, 284 + bob / 2)
                } else {
                    (kx(if right { 2 } else { 4 }), 281 + bob / 2)
                };
                let pos = &mut self.paws[hand];
                if *pos == 0. {
                    *pos = x as f32;
                }
                *pos += (x as f32 - *pos) * (1. - (-dt * 85.).exp());
                f.insert(11 + hand, (12, *pos as i32, y - 51, hand == 1));
                f.push((9, *pos as i32 - 58, y - 89, hand == 1));
            }
            for i in 0..7 {
                f.push((if lit[i] { 14 + i % 2 } else { 13 }, kx(i) - 21, 442, false));
                if lit[i] && t - self.hits[i] < 0.095 {
                    f.push((11, kx(i) - 21, if i % 2 == 1 { 379 } else { 317 }, false));
                }
            }
        }
        f.insert(
            0,
            (10, 66, 119 + (t.mul_add(4., 0.).sin() * 10.) as i32, false),
        );
        f.insert(
            0,
            (10, 578, 119 + ((t * 4. + 1.5).sin() * 10.) as i32, true),
        );
        f
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_mania_keys_are_white_at_rest_and_light_on_hit() {
        for layout in Layout::ALL
            .into_iter()
            .filter(|l| !matches!(l, Layout::Iidx | Layout::O2Jam))
        {
            let mut m = Motion {
                layout,
                ..Default::default()
            };
            for (t, pressed, sprite) in [(1., false, 17), (2., true, 18), (3., false, 17)] {
                let f = m.tick(t, [pressed; 9], None, &Profile::default(), false);
                assert_eq!(f.iter().filter(|s| s.0 == sprite).count(), layout.lanes());
                assert!(!f.iter().any(|s| s.0 >= 19));
            }
        }
    }
    #[test]
    fn key_banks_face_chen_and_show_only_playable_lanes() {
        for layout in Layout::ALL.into_iter().skip(1) {
            let mut m = Motion {
                layout,
                ..Default::default()
            };
            let f = m.tick(1., [true; 9], None, &Profile::default(), false);
            let keys: Vec<_> = f.iter().filter(|s| s.0 >= 17).collect();
            assert_eq!(keys.len(), layout.lanes());
            assert!(keys.windows(2).all(|pair| pair[0].1 > pair[1].1));
            assert_eq!(
                f.iter().filter(|s| matches!(s.0, 14 | 15)).count(),
                layout.lanes()
            );
            assert!(!f.iter().any(|s| matches!(s.0, 3 | 8)));
            if layout == Layout::O2Jam {
                assert_eq!(keys[3].0, 22);
                assert!(keys[3].2 < keys[2].2);
            }
        }
    }
    #[test]
    fn chens_view_with_chord_and_scratch() {
        for right in [false, true] {
            let mut m = Motion::default();
            let mut keys = [true; 9];
            keys[7] = false;
            let f = m.tick(1., keys, None, &Profile::default(), right);
            assert!(f[6].1 > f[12].1 && f[6].2 < f[7].2);
            assert_eq!(f.iter().filter(|s| matches!(s.0, 14 | 15)).count(), 7);
            let paws: Vec<_> = f.iter().filter(|s| s.0 == 9).collect();
            assert_eq!(paws.len(), 2);
            assert_eq!(
                paws[usize::from(!right)].1 + 58,
                if right { 223 } else { 653 }
            );
            assert_eq!(paws[usize::from(right)].1 + 58, f[12].1 + 36);
        }
    }
    #[test]
    fn wrap_and_reversal() {
        let mut m = Motion::default();
        let p = Profile::default();
        for (i, (v, dir)) in [(32700, 0), (-32700, 1), (32700, -1)]
            .into_iter()
            .enumerate()
        {
            m.tick(i as f64, [false; 9], Some(v), &p, false);
            assert_eq!(m.dir, dir);
        }
    }
    #[test]
    fn chord_and_release() {
        let mut m = Motion::default();
        let mut b = [false; 9];
        b[0] = true;
        b[3] = true;
        for (t, active) in [(1., true), (1.02, true), (1.1, false)] {
            let f = m.tick(t, b, None, &Profile::default(), false);
            assert_eq!(f[6].0 == 5, active);
            assert_eq!(f[9].0 == 7, active);
            b.fill(false);
        }
    }
    #[test]
    fn jitter_and_stop() {
        let mut m = Motion::default();
        for v in [100, 110, 91, 118] {
            m.tick(1., [false; 9], Some(v), &Profile::default(), false);
        }
        assert_eq!(m.dir, 0);
        let mut b = [false; 9];
        b[7] = true;
        m.tick(2., b, None, &Profile::default(), false);
        assert_eq!(m.dir, -1);
        assert!(m.scratch_until < 2.2);
    }
}
