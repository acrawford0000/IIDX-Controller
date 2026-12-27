use crate::{
    art,
    input::{self, Config, Shared, State},
    obs,
};
use eframe::egui::{self, Key, ViewportCommand as Cmd, pos2, vec2};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
pub struct App {
    shared: Shared,
    images: Vec<egui::TextureHandle>,
    settings: bool,
    background_open: bool,
    path: PathBuf,
    saved: Config,
    obs: bool,
    notice: String,
    hint: bool,
}
fn level(ctx: &egui::Context, on: bool) {
    ctx.send_viewport_cmd(Cmd::WindowLevel(if on {
        egui::WindowLevel::AlwaysOnTop
    } else {
        egui::WindowLevel::Normal
    }));
}
impl App {
    pub fn new(ctx: &egui::Context) -> Self {
        let path = std::env::var_os("PAWDECK_CONFIG")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::config_dir()
                    .unwrap_or_default()
                    .join("PawDeck/settings.json")
            });
        let saved: Config = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        level(ctx, saved.top);
        let shared = Arc::new(Mutex::new(State {
            cfg: saved.clone(),
            ..Default::default()
        }));
        let sprites = art::sprites();
        let images = sprites
            .iter()
            .enumerate()
            .map(|(i, p)| {
                ctx.load_texture(
                    i.to_string(),
                    egui::ColorImage::from_rgba_premultiplied(
                        [p.width() as usize, p.height() as usize],
                        p.data(),
                    ),
                    Default::default(),
                )
            })
            .collect();
        let obs = obs::start(
            shared.clone(),
            sprites.iter().map(|p| p.encode_png().unwrap()).collect(),
        );
        let s = shared.clone();
        thread::spawn(move || {
            if let Err(e) = input::run(s.clone()) {
                s.lock().unwrap().status = e;
            }
        });
        Self {
            shared,
            images,
            settings: false,
            background_open: false,
            hint: !path.exists() || saved.source == "demo",
            path,
            saved,
            obs,
            notice: String::new(),
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.draw(ctx);
    }
}
impl App {
    fn draw(&mut self, ctx: &egui::Context) {
        let mut s = self.shared.lock().unwrap();
        s.local = ctx.input(|i| {
            [
                Key::Z,
                Key::S,
                Key::X,
                Key::D,
                Key::C,
                Key::F,
                Key::V,
                Key::A,
                Key::G,
            ]
            .map(|k| i.focused && i.key_down(k))
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.settings = false;
            self.background_open = false;
            s.learn = None;
        }
        if ctx.input(|i| i.key_pressed(Key::F1)) {
            self.settings = !self.settings;
            self.background_open = false;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                if let Some([r, g, b]) = s.cfg.background() {
                    ui.painter()
                        .rect_filled(rect, 0., egui::Color32::from_rgb(r, g, b));
                }
                let scale = (rect.width() / 800.).min(rect.height() / 480.);
                let origin = rect.center() - vec2(400., 240.) * scale;
                for &(id, x, y, flip) in &s.frame {
                    if id == 12 {
                        let a = origin + vec2(if flip { 506. } else { 294. }, 263.) * scale;
                        let b = origin + vec2(x as f32, y as f32) * scale;
                        for (w, r, g, blue) in [(59., 41, 25, 45), (44., 255, 248, 236)] {
                            ui.painter().line_segment(
                                [a, b],
                                egui::Stroke::new(w * scale, egui::Color32::from_rgb(r, g, blue)),
                            );
                        }
                        continue;
                    }
                    let img = &self.images[id];
                    let dst = egui::Rect::from_min_size(
                        origin + vec2(x as f32, y as f32) * scale,
                        img.size_vec2() * (0.5 * scale),
                    );
                    let uv = egui::Rect {
                        min: pos2(flip as u8 as f32, 0.),
                        max: pos2((!flip) as u8 as f32, 1.),
                    };
                    ui.painter().image(img.id(), dst, uv, egui::Color32::WHITE);
                }
                if self.settings {
                    self.hint = false;
                }
                if self.hint && !self.settings {
                    let r = egui::Rect::from_min_size(rect.min + vec2(6., 6.), vec2(157., 27.));
                    ui.painter()
                        .rect_filled(r, 8., egui::Color32::from_rgb(38, 30, 50));
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        "Right-click or F1  ·  Setup",
                        egui::FontId::proportional(12.),
                        egui::Color32::WHITE,
                    );
                }
                // A barely visible hit area keeps transparent corners resizable on Windows.
                if s.cfg.transparent {
                    for p in [rect.min, rect.right_top(), rect.left_bottom(), rect.max] {
                        ui.painter().rect_filled(
                            egui::Rect::from_center_size(p, vec2(48., 48.)),
                            0.,
                            egui::Color32::from_black_alpha(2),
                        );
                    }
                }
                let response =
                    ui.interact(rect, ui.id().with("overlay"), egui::Sense::click_and_drag());
                if let Some(pos) = response.hover_pos() {
                    use egui::{CursorIcon as C, ResizeDirection as D};
                    let corner = match (
                        pos.x < 24.,
                        pos.x > rect.right() - 24.,
                        pos.y < 24.,
                        pos.y > rect.bottom() - 24.,
                    ) {
                        (true, _, true, _) => Some((D::NorthWest, C::ResizeNwSe)),
                        (true, _, _, true) => Some((D::SouthWest, C::ResizeNeSw)),
                        (_, true, true, _) => Some((D::NorthEast, C::ResizeNeSw)),
                        (_, true, _, true) => Some((D::SouthEast, C::ResizeNwSe)),
                        _ => None,
                    };
                    if let Some((dir, cursor)) = corner {
                        ctx.set_cursor_icon(cursor);
                        if ctx.input(|i| i.pointer.primary_pressed()) {
                            ctx.send_viewport_cmd(Cmd::BeginResize(dir));
                        }
                    } else if response.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(Cmd::StartDrag);
                    }
                }
                if response.double_clicked() {
                    self.settings = true;
                    self.background_open = false;
                }
                response.context_menu(|ui| {
                    self.hint = false;
                    ui.heading("PawDeck");
                    if ui.button("Controller & OBS…").clicked() {
                        self.settings = true;
                        self.background_open = false;
                        ui.close_menu();
                    }
                    if ui.button("Background color…").clicked() {
                        self.background_open = true;
                        self.settings = false;
                        ui.close_menu();
                    }
                    if ui.checkbox(&mut s.cfg.top, "Always on top").changed() {
                        level(ctx, s.cfg.top);
                    }
                    if cfg!(target_os = "linux") {
                        ui.small("On Wayland use a compositor rule.");
                    }
                    ui.checkbox(&mut s.cfg.right, "2P  ·  Chen’s right, viewer’s left");
                    ui.separator();
                    ui.horizontal(|ui| {
                        for w in [400., 600., 800., 1000.] {
                            if ui.button(format!("{w}")).clicked() {
                                ctx.send_viewport_cmd(Cmd::InnerSize(vec2(w, w * 0.6)));
                                ui.close_menu();
                            }
                        }
                    });
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(Cmd::Close);
                    }
                });
            });
        let mut done = false;
        egui::Window::new("Background color")
            .open(&mut self.background_open)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0., 0.))
            .resizable(false)
            .collapsible(false)
            .default_width(234.)
            .max_height(ctx.screen_rect().height() - 61.)
            .vscroll(true)
            .show(ctx, |ui| {
                use egui::color_picker::{Alpha, color_picker_color32};
                ui.horizontal(|ui| {
                    ui.checkbox(&mut s.cfg.transparent, "Transparent");
                    if ui.button("Done").clicked() {
                        done = true;
                    }
                });
                let [r, g, b] = s.cfg.background_rgb;
                let mut color = egui::Color32::from_rgb(r, g, b);
                if color_picker_color32(ui, &mut color, Alpha::Opaque)
                    && color != egui::Color32::from_rgb(r, g, b)
                {
                    let [red, green, blue, _] = color.to_array();
                    s.cfg.background_rgb = [red, green, blue];
                    s.cfg.transparent = false;
                }
                ui.small("Applies to the window and OBS.");
            });
        if done {
            self.background_open = false;
        }
        let mut done = false;
        egui::Window::new("PawDeck   /   Setup")
            .open(&mut self.settings)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0., 0.))
            .collapsible(false)
            .resizable(false)
            .default_width(340.)
            .max_height(ctx.screen_rect().height() - 61.)
            .vscroll(true)
            .show(ctx, |ui| {
                show_controls(ui, &mut s, &mut done, self.obs, &self.notice);
            });

        if done {
            self.settings = false;
        }
        if !self.settings {
            s.learn = None;
        }
        if s.cfg != self.saved && !ctx.input(|i| i.pointer.primary_down()) {
            let result = fs::create_dir_all(self.path.parent().unwrap())
                .and_then(|_| fs::write(&self.path, serde_json::to_vec_pretty(&s.cfg)?));
            if result.is_err() {
                self.notice = "Could not save settings".into();
            }
            self.saved = s.cfg.clone();
        }
        drop(s);
        ctx.request_repaint_after(Duration::from_millis(12));
    }
}

fn show_controls(ui: &mut egui::Ui, s: &mut State, done: &mut bool, obs: bool, notice: &str) {
    let old = s.cfg.source.clone();
    let name = s
        .devices
        .iter()
        .find(|(id, _)| id == &old)
        .map_or("Waiting for device", |d| d.1.as_str());
    egui::ComboBox::from_id_salt("source")
        .width(330.)
        .selected_text(name)
        .show_ui(ui, |ui| {
            for (id, label) in &s.devices {
                ui.selectable_value(&mut s.cfg.source, id.clone(), label);
            }
        });
    if old != s.cfg.source {
        s.learn = None;
    }
    ui.label(&s.status);
    if s.cfg.source == "local" {
        ui.label("Keys   Z S X D C F V     /     Scratch   A G");
    } else if s.cfg.source == "demo" {
        ui.label("Choose your controller above, or try the focused keyboard without hardware.");
    } else {
        let key = s.cfg.source.starts_with("key");
        ui.small("Click a binding, then press its input. Right-click to clear.");
        let p = input::profile(&mut s.cfg);
        ui.horizontal_wrapped(|ui| {
            for (i, binding) in p.buttons.iter_mut().enumerate() {
                let label = if i < 7 {
                    format!("K{}", i + 1)
                } else if i == 7 {
                    "CCW".into()
                } else {
                    "CW".into()
                };
                let code = *binding;
                let val = if s.learn == Some(i) {
                    "…".into()
                } else if code == u16::MAX {
                    "–".into()
                } else {
                    code.to_string()
                };
                let b = ui.selectable_label(s.held.contains(&code), format!("{label}\n {val}"));
                if b.clicked() {
                    s.learn = if s.learn == Some(i) { None } else { Some(i) };
                }
                if b.secondary_clicked() {
                    *binding = u16::MAX;
                    s.learn = None;
                }
            }
        });
        if !key {
            ui.label(format!("Pressed   {:?}", s.held));
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut p.axis, None, "Digital only");
                for (i, v) in s.axes.iter().enumerate() {
                    ui.selectable_value(&mut p.axis, Some(i), format!("Axis {i}   {v:6}"));
                }
            });
            if p.axis.is_some() {
                ui.checkbox(&mut p.spring, "Centered axis (returns to zero)");
                ui.add(
                    egui::Slider::new(&mut p.threshold, 1..=24000)
                        .logarithmic(true)
                        .text("Threshold"),
                );
            }
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut p.reverse, "Reverse");
            ui.add(egui::Slider::new(&mut p.gain, 0.2..=6.).text("Speed"));
        });
        if ui.small_button("Reset bindings").clicked() {
            s.cfg.profiles.remove(&old);
            s.learn = None;
        }
    }
    ui.separator();
    ui.checkbox(&mut s.cfg.right, "2P  ·  Chen’s right, viewer’s left");
    if obs {
        ui.horizontal(|ui| {
            ui.label("OBS · 1600 × 960");
            if ui.button("Copy URL").clicked() {
                ui.ctx().copy_text(obs::URL.into());
            }
        });
        ui.monospace(obs::URL);
    } else {
        ui.label("OBS port 27879 busy. Close other copies.");
    }
    if !notice.is_empty() {
        ui.label(notice);
    }
    if ui.button("Done").clicked() {
        *done = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput};

    #[test]
    fn right_click_picker_sets_color_and_restores_transparency() {
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        let path = std::env::temp_dir().join(format!("pawdeck-test-{}.json", std::process::id()));
        let mut app = App {
            shared: Shared::default(),
            images: vec![],
            settings: false,
            background_open: false,
            path: path.clone(),
            saved: Config::default(),
            obs: false,
            notice: String::new(),
            hint: false,
        };
        let shared = app.shared.clone();
        let mut frame = |events| {
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(720., 432.))),
                events,
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| app.draw(ctx));
            output
                .shapes
                .into_iter()
                .filter_map(|s| {
                    if let egui::Shape::Text(t) = s.shape {
                        Some((t.galley.text().to_string(), t.pos + t.galley.size() / 2.))
                    } else {
                        None
                    }
                })
                .collect::<std::collections::HashMap<_, _>>()
        };
        frame(vec![]);
        let mut click = |pos, button| {
            frame(vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(vec![Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers: Default::default(),
                }]);
            }
            frame(vec![]);
            frame(vec![])
        };
        let menu = click(pos2(100., 100.), PointerButton::Secondary);
        let picker = click(menu["Background color…"], PointerButton::Primary);

        let checkbox = picker["Transparent"];
        assert_eq!(shared.lock().unwrap().cfg.background(), None);
        click(checkbox + vec2(0., 130.), PointerButton::Primary);
        let selected = shared
            .lock()
            .unwrap()
            .cfg
            .background()
            .expect("chosen color");
        assert_ne!(selected, Config::default().background_rgb);
        click(checkbox, PointerButton::Primary);
        let saved: Config = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        fs::remove_file(path).unwrap();
        assert!(saved.transparent);
        assert_eq!(saved.background_rgb, selected);
    }
}
