use crate::layout::Layout;
use crate::motion::{Frame, Motion, Profile};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Config {
    pub source: String,
    pub layout: Layout,
    pub profiles: BTreeMap<String, Profile>,
    pub right: bool,
    pub top: bool,
    pub transparent: bool,
    pub background_rgb: [u8; 3],
}
impl Default for Config {
    fn default() -> Self {
        Self {
            source: "demo".into(),
            layout: Layout::Iidx,
            profiles: BTreeMap::new(),
            right: false,
            top: false,
            transparent: true,
            background_rgb: [222, 215, 252],
        }
    }
}
impl Config {
    pub fn background(&self) -> Option<[u8; 3]> {
        (!self.transparent).then_some(self.background_rgb)
    }
}
#[cfg(test)]
mod background_tests {
    use super::*;
    #[test]
    fn existing_iidx_bindings_are_independent_of_mania_and_o2jam() {
        let mut cfg = Config {
            source: "joy:test".into(),
            ..Default::default()
        };
        profile(&mut cfg).buttons[0] = 45;
        for (i, layout) in Layout::ALL.iter().enumerate().skip(1) {
            cfg.layout = *layout;
            assert_eq!(profile(&mut cfg).buttons[0], 0);
            profile(&mut cfg).buttons[0] = i as u16;
        }
        cfg.layout = Layout::Iidx;
        assert_eq!(profile(&mut cfg).buttons[0], 45);
        assert_eq!(cfg.profiles.len(), 9);
    }
    #[test]
    fn focused_bindings_persist_per_layout_and_never_use_old_dummy_indices() {
        let mut s = State::default();
        s.cfg.source = "local".into();
        s.cfg.layout = Layout::Mania4;
        s.cfg
            .profiles
            .insert("Mania4/local".into(), Profile::default());
        assert_eq!(profile(&mut s.cfg).buttons[..4], [32, 33, 36, 37]);
        s.learn = Some(0);
        assert!(s.local_event(30, true));
        assert!(s.local.is_empty());
        s.local_event(30, false);
        s.local_event(30, true);
        s.local_event(33, true);
        s.local_event(33, false);
        assert_eq!(s.local, [30]);
        assert_eq!(s.taps, [30, 33]);
        s.release_local();
        assert!(s.local.is_empty() && s.taps.is_empty());
        let mut cfg: Config = serde_json::from_slice(&serde_json::to_vec(&s.cfg).unwrap()).unwrap();
        assert_eq!(profile(&mut cfg).buttons[0], 30);
        cfg.layout = Layout::Mania5;
        assert_eq!(profile(&mut cfg).buttons[0], 32);
        cfg.layout = Layout::Iidx;
        s.cfg = cfg;
        s.learn = Some(8);
        assert!(s.local_event(42, true));
        assert_eq!(profile(&mut s.cfg).buttons[8], 42);
    }
    #[test]
    fn background_check_needs_a_fresh_mapped_hit_after_focus_loss() {
        let mut check = KeyboardCheck::default();
        check.sample(true, false, true);
        assert!(check.input_seen && !check.mapped);
        check.sample(true, true, true);
        check.sample(true, true, false);
        assert!(check.mapped && !check.background);
        check.sample(false, false, false);
        check.sample(true, true, false);
        assert!(check.background);
    }
    #[test]
    fn x11_maps_simultaneous_physical_keys_to_linux_codes() {
        let mut keys = [0; 32];
        keys[5] = 0b11; // X11 keycodes 40 and 41 (D and F)
        keys[8] = 0b10; // X11 keycode 65 (Space)
        let mut held = Vec::new();
        decode_x11_keys(&keys, &mut held);
        assert_eq!(held, [32, 33, 57]);
    }
    #[test]
    fn older_settings_keep_their_layout_and_start_transparent() {
        let cfg: Config = serde_json::from_str(r#"{"right":true,"top":true}"#).unwrap();
        assert!(cfg.right && cfg.top);
        assert_eq!(cfg.background(), None);
    }
    #[test]
    fn transparency_preserves_the_last_solid_color() {
        let mut cfg = Config {
            background_rgb: [17, 98, 234],
            transparent: false,
            ..Default::default()
        };
        assert_eq!(cfg.background(), Some([17, 98, 234]));
        cfg.transparent = true;
        let mut restored: Config =
            serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(restored.background(), None);
        restored.transparent = false;
        assert_eq!(restored.background(), Some([17, 98, 234]));
    }
}
#[derive(Default)]
pub struct State {
    #[cfg(target_os = "linux")]
    pub denied: Option<u32>,
    #[cfg(target_os = "linux")]
    pub recommended: Option<String>,
    pub focused: bool,
    pub check: KeyboardCheck,
    pub cfg: Config,
    pub devices: Vec<(String, String)>,
    pub status: String,
    pub held: Vec<u16>,
    pub axes: Vec<i16>,
    pub learn: Option<usize>,
    pub frame: Frame,
    pub local: Vec<u16>,
    pub taps: Vec<u16>,
}
#[derive(Default)]
pub struct KeyboardCheck {
    pub input_seen: bool,
    pub mapped: bool,
    pub background: bool,
    was_down: bool,
}
impl KeyboardCheck {
    fn sample(&mut self, any: bool, mapped: bool, focused: bool) {
        self.input_seen |= any;
        self.mapped |= mapped;
        // Releasing focus with an existing held key must not count as a new hit.
        self.background |= mapped && !self.was_down && !focused;
        self.was_down = mapped;
    }
}
pub type Shared = Arc<Mutex<State>>;
pub fn profile(cfg: &mut Config) -> &mut Profile {
    let focused = cfg.source == "local";
    let key = focused || cfg.source.starts_with("key:");
    let layout = cfg.layout;
    cfg.profiles
        .entry(layout.profile_id(&cfg.source))
        .or_insert_with(|| {
            if key {
                Profile {
                    axis: None,
                    buttons: layout.keyboard(focused),
                    ..Default::default()
                }
            } else {
                Profile::default()
            }
        })
}
fn demo(t: f64, layout: Layout) -> [bool; 9] {
    if layout != Layout::Iidx {
        let mut b = [false; 9];
        let n = layout.lanes();
        let beat = (t * 5.) as usize;
        if (t * 5.).fract() < 0.62 {
            let k = beat % n;
            b[k] = true;
            if beat % 4 == 3 {
                b[n - 1 - k] = true;
            }
        }
        return b;
    }
    let n = (t * 6.) as usize;
    let mut b = [false; 9];
    if (t * 6.).fract() < 0.63 {
        b[[0, 1, 2, 4, 3, 6, 5, 2, 1, 3, 5, 6, 4, 5, 3, 2][n % 16]] = true;
        if n.is_multiple_of(4) {
            b[5] = true;
        }
    }
    if n % 16 >= 10 {
        b[7 + (n / 2) % 2] = true;
    }
    b
}
impl State {
    pub fn release_local(&mut self) {
        self.local.clear();
        self.taps.clear();
    }
    pub fn local_event(&mut self, code: u16, pressed: bool) -> bool {
        if self.cfg.source != "local" {
            return false;
        }
        if !pressed {
            self.local.retain(|&k| k != code);
            return false;
        }
        if let Some(slot) = self.learn.take() {
            profile(&mut self.cfg).buttons[slot] = code;
            return true;
        }
        if !profile(&mut self.cfg).buttons.contains(&code) {
            return false;
        }
        if !self.local.contains(&code) {
            self.local.push(code);
            if !self.taps.contains(&code) {
                self.taps.push(code);
            }
        }
        false
    }
}
#[cfg(any(target_os = "linux", test))]
pub fn decode_x11_keys(keys: &[u8; 32], held: &mut Vec<u16>) {
    // The Linux XKB evdev mapping offsets physical keycodes by eight.
    for (byte, &mask) in keys.iter().enumerate().skip(1) {
        if mask != 0 {
            for bit in 0..8 {
                if mask & (1 << bit) != 0 {
                    held.push(((byte - 1) * 8 + bit) as u16);
                }
            }
        }
    }
}

pub fn run(shared: Shared) -> Result<(), String> {
    sdl2::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
    let sdl = sdl2::init()?;
    let js = sdl.joystick()?;
    let mut pump = sdl.event_pump()?;
    let mut joy: Option<sdl2::joystick::Joystick> = None;
    #[cfg(target_os = "linux")]
    let mut keyboard = crate::linux_keys::Keyboard::default();
    let mut source = String::new();
    let mut motion = Motion::default();
    let start = Instant::now();
    let mut refresh = 0.;
    let mut previous: Vec<u16> = Vec::new();
    let mut last_axis = None;
    let mut profile_id = String::new();
    let mut active_layout = Layout::Iidx;
    let mut held = Vec::with_capacity(12);
    let mut axes = Vec::with_capacity(4);
    loop {
        let t = start.elapsed().as_secs_f64();
        held.clear();
        axes.clear();
        for event in pump.poll_iter() {
            if let sdl2::event::Event::JoyButtonDown {
                which, button_idx, ..
            } = event
                && joy.as_ref().is_some_and(|j| j.instance_id() == which)
            {
                held.push(button_idx as u16);
            }
        }
        let changed = {
            let state = shared.lock().expect("input state");
            let changed = source != state.cfg.source;
            if changed || active_layout != state.cfg.layout {
                motion = Motion::default();
                previous.clear();
                source.clone_from(&state.cfg.source);
                active_layout = state.cfg.layout;
                profile_id = active_layout.profile_id(&source);
            }
            changed
        };
        if changed || joy.as_ref().is_some_and(|j| !j.attached()) {
            joy = None;
            #[cfg(target_os = "linux")]
            {
                keyboard = Default::default();
            }
            motion = Motion::default();
            previous.clear();
            held.clear();
            refresh = 0.;
        }
        if t >= refresh {
            refresh = t + 1.5;
            let mut devices = vec![
                ("demo".into(), "Demo rhythm".into()),
                ("local".into(), "Keyboard · focused window".into()),
            ];
            #[cfg(windows)]
            devices.push(("key:win".into(), "Keyboard · background".into()));
            #[cfg(target_os = "linux")]
            keyboard.refresh(&source, &mut devices);
            let mut counts = BTreeMap::new();
            for i in 0..js.num_joysticks()? {
                let Ok(guid) = js.device_guid(i) else {
                    continue;
                };
                let n = counts.entry(guid.string()).or_insert(0);
                *n += 1;
                let id = format!("joy:{}:{n}", guid.string());
                let label = format!("{} #{}", js.name_for_index(i).unwrap_or_default(), n);
                if source == id && joy.is_none() {
                    joy = js.open(i).ok();
                }
                devices.push((id, label));
            }
            let mut s = shared.lock().expect("input state");
            #[cfg(target_os = "linux")]
            {
                s.recommended = keyboard.recommended.clone();
                s.denied = keyboard.denied;
            }
            s.devices = devices;
        }
        let mut connected = true;
        if let Some(j) = &joy {
            read_joystick(j, &mut held, &mut axes);
        } else if source.starts_with("joy") {
            connected = false;
        }
        if source.starts_with("key") {
            #[cfg(windows)]
            {
                let s = shared.lock().unwrap();
                let learning = s.learn.is_some();
                let codes = s
                    .cfg
                    .profiles
                    .get(&profile_id)
                    .map(|p| p.buttons)
                    .unwrap_or_default();
                drop(s);
                for code in 8..=254u16 {
                    if learning && matches!(code, 16..=18) {
                        continue;
                    }
                    if !learning && !codes.contains(&code) {
                        continue;
                    }
                    // SAFETY: GetAsyncKeyState accepts a virtual-key integer and takes no pointers.
                    if unsafe {
                        windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(
                            i32::from(code),
                        )
                    } < 0
                    {
                        held.push(code);
                    }
                }
            }
            #[cfg(target_os = "linux")]
            {
                connected = keyboard.poll(&mut held);
            }
        }
        let mut s = shared.lock().unwrap();
        if s.cfg.source != source || active_layout != s.cfg.layout {
            drop(s);
            continue;
        }
        if source != "local"
            && let Some(slot) = s.learn
            && let Some(&key) = held.iter().find(|k| !previous.contains(k))
        {
            profile(&mut s.cfg).buttons[slot] = key;
            s.learn = None;
        }
        if source == "local" {
            held.extend_from_slice(&s.local);
            held.append(&mut s.taps);
            held.sort_unstable();
            held.dedup();
        }
        let right = s.cfg.right;
        if !s.cfg.profiles.contains_key(&profile_id) {
            profile(&mut s.cfg);
        }
        let p = &s.cfg.profiles[&profile_id];
        let any_key = !held.is_empty();
        if source.starts_with("key:") && s.learn.is_none() {
            held.retain(|key| p.buttons.contains(key));
        }
        let buttons = if source == "demo" {
            demo(t, active_layout)
        } else {
            p.buttons.map(|code| held.contains(&code))
        };
        let axis = if active_layout == Layout::Iidx {
            p.axis.and_then(|i| axes.get(i).copied())
        } else {
            None
        };
        let mode = (p.axis, p.spring, p.reverse);
        if Some(mode) != last_axis {
            motion = Motion::default();
            last_axis = Some(mode);
        }
        motion.layout = active_layout;
        s.frame = motion.tick(t, buttons, axis, p, right);
        if source.starts_with("key:") {
            let focused = s.focused;
            s.check.sample(
                any_key,
                buttons[..active_layout.keys().len()].contains(&true),
                focused,
            );
        }
        let status = if connected {
            "Ready"
        } else {
            "Unavailable · retrying"
        };
        #[cfg(target_os = "linux")]
        let status = if source.starts_with("key:") {
            keyboard.status.as_str()
        } else {
            status
        };
        if s.status != status {
            s.status.clear();
            s.status.push_str(status);
        }
        previous.clone_from(&held);
        std::mem::swap(&mut s.held, &mut held);
        std::mem::swap(&mut s.axes, &mut axes);
        drop(s);
        thread::sleep(Duration::from_millis(
            if source == "demo" || source == "local" {
                8
            } else {
                3
            },
        ));
    }
}

fn read_joystick(j: &sdl2::joystick::Joystick, held: &mut Vec<u16>, axes: &mut Vec<i16>) {
    for i in 0..j.num_buttons() {
        if j.button(i) == Ok(true) {
            held.push(i as u16);
        }
    }
    for h in 0..j.num_hats() {
        if let Ok(hat) = j.hat(h) {
            for bit in 0..4 {
                if hat.to_raw() & (1 << bit) != 0 {
                    held.push(256 + h as u16 * 4 + bit);
                }
            }
        }
    }
    axes.extend((0..j.num_axes()).map(|i| j.axis(i).unwrap_or_default()));
    held.sort_unstable();
    held.dedup();
}
#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn virtual_iidx_chord_hat_and_axis() {
        use sdl2::sys::*;
        let sdl = sdl2::init().unwrap();
        let subsystem = sdl.joystick().unwrap();
        // SAFETY: SDL joystick subsystem is active. All control counts are small and positive.
        let idx = unsafe {
            SDL_JoystickAttachVirtual(SDL_JoystickType::SDL_JOYSTICK_TYPE_UNKNOWN, 2, 11, 1)
        };
        assert!(idx >= 0);
        let j = subsystem.open(idx as u32).unwrap();
        // SAFETY: j keeps this SDL instance alive until the end of the test.
        let ptr = unsafe { SDL_JoystickFromInstanceID(j.instance_id() as i32) };
        assert!(!ptr.is_null());
        // SAFETY: The virtual joystick has eleven buttons, two axes and one hat. All indices are in range.
        unsafe {
            for k in [0, 2, 6] {
                assert_eq!(SDL_JoystickSetVirtualButton(ptr, k, 1), 0);
            }
            assert_eq!(SDL_JoystickSetVirtualAxis(ptr, 1, -12456), 0);
            assert_eq!(SDL_JoystickSetVirtualHat(ptr, 0, 2), 0);
        }
        subsystem.update();
        let mut held = vec![];
        let mut axes = vec![];
        read_joystick(&j, &mut held, &mut axes);
        assert_eq!(held, [0, 2, 6, 257]);
        assert_eq!(axes[1], -12456);
        drop(j);
        // SAFETY: This test owns the attached virtual device at idx.
        unsafe {
            SDL_JoystickDetachVirtual(idx);
        }
    }
}
