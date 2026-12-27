#![cfg_attr(windows, windows_subsystem = "windows")]
mod desktop;
mod input;
#[cfg(any(target_os = "linux", test))]
mod keyboard_nodes;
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
