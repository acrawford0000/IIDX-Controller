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
    pub cfg: Config,
    pub devices: Vec<(String, String)>,
    pub status: String,
    pub held: Vec<u16>,
    pub axes: Vec<i16>,
    pub learn: Option<usize>,
    pub frame: Frame,
    pub local: [bool; 9],
}
pub type Shared = Arc<Mutex<State>>;
pub fn profile(cfg: &mut Config) -> &mut Profile {
    let key = cfg.source.starts_with("key");
    let layout = cfg.layout;
    cfg.profiles
        .entry(layout.profile_id(&cfg.source))
        .or_insert_with(|| {
            if key {
                Profile {
                    axis: None,
                    buttons: layout.keyboard(),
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
#[cfg(target_os = "linux")]
fn keyboards() -> Vec<(String, String)> {
    evdev::enumerate()
        .filter_map(|(path, d)| {
            let keys = d.supported_keys()?;
            if !keys.iter().any(|k| k.0 > 0 && k.0 < 256) {
                return None;
            }
            let name = d.name().unwrap_or("Keyboard");
            let id = format!("key:{name}:{}", d.physical_path().unwrap_or_default());
            Some((id, format!("{name} ({})", path.display())))
        })
        .collect()
}
pub fn run(shared: Shared) -> Result<(), String> {
    sdl2::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
    let sdl = sdl2::init()?;
    let js = sdl.joystick()?;
    let mut pump = sdl.event_pump()?;
    let mut joy: Option<sdl2::joystick::Joystick> = None;
    #[cfg(target_os = "linux")]
    let mut keyboard: Option<evdev::Device> = None;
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
                keyboard = None;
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
            for (id, label) in keyboards() {
                if id == source && keyboard.is_none() {
                    keyboard = evdev::enumerate()
                        .find(|(_, d)| {
                            format!(
                                "key:{}:{}",
                                d.name().unwrap_or("Keyboard"),
                                d.physical_path().unwrap_or_default()
                            ) == id
                        })
                        .map(|(_, d)| d);
                }
                devices.push((id, label));
            }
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
            shared.lock().unwrap().devices = devices;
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
                if let Some(keys) = keyboard.as_ref().and_then(|d| d.get_key_state().ok()) {
                    held.extend(keys.iter().map(|k| k.0));
                } else {
                    keyboard = None;
                    connected = false;
                }
            }
        }
        let mut s = shared.lock().unwrap();
        if s.cfg.source != source || active_layout != s.cfg.layout {
            drop(s);
            continue;
        }
        if let Some(slot) = s.learn
            && let Some(&key) = held.iter().find(|k| !previous.contains(k))
        {
            profile(&mut s.cfg).buttons[slot] = key;
            s.learn = None;
        }
        let local = s.local;
        let right = s.cfg.right;
        if !s.cfg.profiles.contains_key(&profile_id) {
            profile(&mut s.cfg);
        }
        let p = &s.cfg.profiles[&profile_id];
        let buttons = if source == "demo" {
            demo(t, active_layout)
        } else if source == "local" {
            local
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
        let status = if connected {
            "Ready"
        } else {
            "Unavailable · retrying"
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
