#![cfg_attr(windows, windows_subsystem = "windows")]
mod desktop;
mod input;
mod layout;
#[cfg(target_os = "linux")]
mod linux_keys;
mod motion;
mod obs;
mod scene;
mod ui;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    desktop::run()
}
