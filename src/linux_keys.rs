//! Opt-in keyboard input. Use a single read-only evdev node or the X server key map.
use crate::keyboard_nodes::{Node, candidates};
use evdev::{Device, EventType};
use std::{fs, io, path::Path};
use x11rb::{protocol::xproto::ConnectionExt, rust_connection::RustConnection};

#[derive(Default)]
pub struct Keyboard {
    device: Option<Device>,
    x11: Option<RustConnection>,
    pub status: String,
    pub denied: Option<u32>,
    opened: Option<u32>,
    pub recommended: Option<String>,
}

fn open_keyboard(path: &Path) -> io::Result<Device> {
    let device = Device::try_from(fs::File::open(path)?)?;
    device.set_nonblocking(true)?;
    Ok(device)
}

impl Keyboard {
    pub fn refresh(&mut self, source: &str, choices: &mut Vec<(String, String)>) {
        self.denied = None;
        self.recommended = None;
        let entries = fs::read_dir("/sys/class/input");
        let mut selected = None;
        if let Ok(entries) = entries {
            let nodes = entries
                .flatten()
                .filter_map(|entry| {
                    let number = entry
                        .file_name()
                        .to_str()?
                        .strip_prefix("event")?
                        .parse()
                        .ok()?;
                    let dir = entry.path().join("device");
                    let read = |file: &str| {
                        fs::read_to_string(dir.join(file))
                            .unwrap_or_default()
                            .trim()
                            .to_owned()
                    };
                    Node::new(
                        read("name"),
                        read("phys"),
                        number,
                        &read("capabilities/key"),
                    )
                })
                .collect();
            for (id, node) in candidates(nodes) {
                let typing = node.typing();
                if typing && self.recommended.is_none() {
                    self.recommended = Some(id.clone());
                }
                let kind = if typing { "Keyboard" } else { "Other keys" };
                let label = format!("{kind} · {} · event{}", node.name, node.number);
                if source == id {
                    selected = Some(node);
                }
                choices.push((id, label));
            }
        }
        if std::env::var_os("DISPLAY").is_some() || source == "key:x11" {
            choices.push((
                "key:x11".to_owned(),
                "Keyboard · X11 / XWayland games only".into(),
            ));
        }
        if source == "key:x11" {
            if self.x11.is_none() {
                self.x11 = RustConnection::connect(None).ok().map(|(conn, _)| conn);
            }
            self.status = if self.x11.is_some() {
                "X11 connected · test a mapped key"
            } else {
                "Cannot connect to X11. Select a physical keyboard."
            }
            .into();
            return;
        }
        if !source.starts_with("key:") {
            return;
        }
        let Some(node) = selected else {
            self.device = None;
            self.opened = None;
            self.status = "Keyboard missing. Reconnect it or select another device.".into();
            return;
        };
        let path = node.path();
        if self.device.is_some() && self.opened == Some(node.number) {
            return;
        }
        self.device = None;
        self.opened = None;
        match open_keyboard(Path::new(&path)) {
            Ok(device) => {
                self.status = if node.typing() {
                    format!("Direct keyboard · {path}")
                } else {
                    format!("{path} · limited key set. Try a Keyboard entry first.")
                };
                self.opened = Some(node.number);
                self.device = Some(device);
            }
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                self.denied = Some(node.number);
                self.status = format!("Permission denied · {path}");
            }
            Err(e) => self.status = format!("Cannot open {path} · {e}"),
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
            self.status = "X11 disconnected. Retrying…".into();
            return false;
        }
        let Some(device) = self.device.as_mut() else {
            return false;
        };
        if let Err(error) = read_keys(device, held) {
            self.device = None;
            self.status = format!("Keyboard read failed · {error}");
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
