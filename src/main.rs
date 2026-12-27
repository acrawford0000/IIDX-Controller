#![cfg_attr(windows, windows_subsystem = "windows")]
mod art;
mod input;
mod motion;
mod obs;
mod ui;
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_app_id("pawdeck")
            .with_inner_size([720., 432.])
            .with_min_inner_size([380., 228.])
            .with_transparent(true)
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "PawDeck",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(&cc.egui_ctx)))),
    )
}
