//! Opt-in keyboard input. Use a single read-only evdev node or the X server key map.
use evdev::{Device, EventType};
use std::{fs, io, path::Path};
use x11rb::{protocol::xproto::ConnectionExt, rust_connection::RustConnection};

#[derive(Default)]
pub struct Keyboard {
    device: Option<Device>,
    x11: Option<RustConnection>,
    pub status: String,
}

fn open_keyboard(path: &Path) -> io::Result<Device> {
    let device = Device::try_from(fs::File::open(path)?)?;
    device.set_nonblocking(true)?;
    Ok(device)
}

impl Keyboard {
    pub fn refresh(&mut self, source: &str, choices: &mut Vec<(String, String)>) {
        if std::env::var_os("DISPLAY").is_some() || source == "key:x11" {
            choices.push((
                "key:x11".into(),
                "Keyboard · background (X11 / XWayland)".into(),
            ));
        }
        if source == "key:x11" && self.x11.is_none() {
            self.x11 = RustConnection::connect(None).ok().map(|(conn, _)| conn);
            self.status = "Cannot connect to X11. Select a physical keyboard.".into();
        }
        // Sysfs lets us show inaccessible keyboards without opening every input device.
        let mut nodes: Vec<_> = fs::read_dir("/sys/class/input")
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name())
            .filter(|n| n.to_string_lossy().starts_with("event"))
            .collect();
        nodes.sort();
        if self.device.is_none() && source.starts_with("key:") && source != "key:x11" {
            self.status = "Keyboard disconnected. Retrying…".into();
        }
        for node in nodes {
            let dir = Path::new("/sys/class/input").join(&node).join("device");
            let read = |file: &str| {
                fs::read_to_string(dir.join(file))
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            };
            let name = read("name");
            let phys = read("phys");
            let id = format!("key:{name}:{phys}");
            let bits = read("capabilities/key");
            // Ignore mouse-only and power-button nodes. Keyboard rows, Space and arrows qualify.
            let has_keys = bits
                .split_whitespace()
                .rev()
                .take(2)
                .enumerate()
                .any(|(i, word)| {
                    u64::from_str_radix(word, 16).is_ok_and(|v| {
                        if i == 0 {
                            v & !3 != 0
                        } else {
                            v & ((1u64 << 48) - 1) != 0
                        }
                    })
                });
            if name.is_empty() || (!has_keys && source != id) {
                continue;
            }
            let path = Path::new("/dev/input").join(node);
            let short = path.display();
            if source == id && self.device.is_none() {
                match open_keyboard(&path) {
                    Ok(device) => self.device = Some(device),
                    Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                        self.status = format!(
                            "Read access needed for {short}. See Linux keyboard setup in README."
                        );
                    }
                    Err(e) => self.status = format!("Cannot open {short} · {e}"),
                }
            }
            choices.push((id, format!("Background · {name} ({short})")));
        }
    }

    pub fn poll(&mut self, held: &mut Vec<u16>) -> bool {
        if let Some(conn) = &self.x11 {
            if let Some(reply) = conn
                .query_keymap()
                .ok()
                .and_then(|cookie| cookie.reply().ok())
            {
                crate::input::decode_x11_keys(&reply.keys, held);
                return true;
            }
            self.x11 = None;
            return false;
        }
        let Some(device) = self.device.as_mut() else {
            return false;
        };
        if read_keys(device, held).is_err() {
            self.device = None;
            self.status = "Keyboard unavailable. Retrying…".into();
            held.clear();
            return false;
        }
        true
    }
}

fn read_keys(device: &mut Device, held: &mut Vec<u16>) -> io::Result<()> {
    // Keep taps that began and ended between two polls. Never grab the device.
    match device.fetch_events() {
        Ok(events) => held.extend(
            events
                .filter(|e| e.event_type() == EventType::KEY && e.value() == 1)
                .map(|e| e.code()),
        ),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
        Err(e) => return Err(e),
    }
    held.extend(device.get_key_state()?.iter().map(|k| k.0));
    held.sort_unstable();
    held.dedup();
    Ok(())
}
