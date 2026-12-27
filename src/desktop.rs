use crate::{scene::Scene, ui::App};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use std::{
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

struct Desktop {
    window: Arc<Window>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    state: egui_winit::State,
    renderer: EguiSoftwareRender,
    app: App,
    scene: Scene,
    deadline: Instant,
    dirty: bool,
    last_frame: crate::motion::Frame,
}
impl Desktop {
    fn new(events: &ActiveEventLoop) -> Result<Self, Box<dyn std::error::Error>> {
        let ctx = egui::Context::default();
        let viewport = egui::ViewportBuilder::default()
            .with_title("PawDeck")
            .with_app_id("pawdeck")
            .with_inner_size([720., 432.])
            .with_min_inner_size([380., 228.])
            .with_transparent(true)
            .with_decorations(false);
        let window = Arc::new(egui_winit::create_window(&ctx, events, &viewport)?);
        softbuffer::present_alpha(true);
        let display = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&display, window.clone())?;
        let state = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        let app = App::new(&ctx);
        if app.shared.lock().expect("input state").cfg.top {
            window.set_window_level(winit::window::WindowLevel::AlwaysOnTop);
        }
        Ok(Self {
            window,
            surface,
            state,
            app,
            scene: Scene::default(),
            renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
            deadline: Instant::now(),
            dirty: true,
            last_frame: Default::default(),
        })
    }
    fn paint(&mut self, events: &ActiveEventLoop) -> Result<(), Box<dyn std::error::Error>> {
        let win = &self.window;
        let size = win.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };
        let mut input = self.state.take_egui_input(win);
        let ctx = self.state.egui_ctx().clone();
        let info = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        egui_winit::update_viewport_info(info, &ctx, win, false);
        let out = ctx.run_ui(input, |ui| self.app.draw(ui));
        self.state.handle_platform_output(win, out.platform_output);
        for (_, v) in out.viewport_output {
            if v.commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close))
            {
                events.exit();
                return Ok(());
            }
            egui_winit::process_viewport_commands(
                &ctx,
                &mut Default::default(),
                v.commands,
                win,
                &mut Vec::new(),
            );
        }
        let jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
        self.surface.resize(w, h)?;
        let mut buffer = self.surface.buffer_mut()?;
        let pixels = bytemuck::cast_slice_mut::<u32, [u8; 4]>(&mut buffer);
        let bg = {
            let s = self.app.shared.lock().expect("input state");
            self.last_frame.clone_from(&s.frame);
            s.cfg.background()
        };
        self.scene
            .draw(pixels, size.width, size.height, &self.last_frame, bg);
        let mut target = BufferMutRef::new(pixels, size.width as usize, size.height as usize);
        self.renderer.render(
            &mut target,
            &jobs,
            &out.textures_delta,
            out.pixels_per_point,
        );
        win.pre_present_notify();
        buffer.present()?;
        Ok(())
    }
}
#[derive(Default)]
struct Runner(Option<Desktop>);
impl ApplicationHandler for Runner {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.0.is_none() {
            self.0 = Some(Desktop::new(events).expect("create PawDeck window"));
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(d) = &mut self.0 else { return };
        if matches!(event, WindowEvent::Focused(false)) {
            let mut s = d.app.shared.lock().expect("input state");
            s.release_local();
            if s.cfg.source == "local" {
                s.learn = None;
            }
        }
        if let WindowEvent::KeyboardInput {
            event: ref key,
            is_synthetic: false,
            ..
        } = event
        {
            use winit::{
                keyboard::{KeyCode, PhysicalKey},
                platform::scancode::PhysicalKeyExtScancode,
            };
            if !key.repeat
                && !matches!(
                    key.physical_key,
                    PhysicalKey::Code(KeyCode::F1 | KeyCode::Escape)
                )
                && let Some(code) = key
                    .physical_key
                    .to_scancode()
                    .and_then(|v| u16::try_from(v).ok())
                && d.app
                    .shared
                    .lock()
                    .expect("input state")
                    .local_event(code, key.state.is_pressed())
            {
                d.dirty = true;
                return;
            }
        }
        let response = d.state.on_window_event(&d.window, &event);
        d.dirty |= response.repaint;
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => {
                d.dirty = false;
                d.deadline = Instant::now() + Duration::from_millis(16);
                if let Err(err) = d.paint(events) {
                    eprintln!("display error: {err}");
                    events.exit();
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if let Some(d) = &mut self.0 {
            let now = Instant::now();
            if d.dirty || now >= d.deadline {
                let changed = d.dirty
                    || d.app.controls_open()
                    || egui::Popup::is_any_open(d.state.egui_ctx())
                    || d.app.shared.lock().expect("input state").frame != d.last_frame;
                if changed {
                    d.window.request_redraw();
                    events.set_control_flow(ControlFlow::Wait);
                    return;
                }
                d.deadline = now + Duration::from_millis(16);
            }
            events.set_control_flow(ControlFlow::WaitUntil(d.deadline));
        }
    }
}
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    EventLoop::new()?.run_app(&mut Runner::default())?;
    Ok(())
}
