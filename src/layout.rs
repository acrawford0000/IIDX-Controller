use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Layout {
    #[default]
    Iidx,
    Mania1,
    Mania2,
    Mania3,
    Mania4,
    Mania5,
    Mania6,
    Mania7,
    O2Jam,
}
impl Layout {
    pub const ALL: [Self; 9] = [
        Self::Iidx,
        Self::Mania1,
        Self::Mania2,
        Self::Mania3,
        Self::Mania4,
        Self::Mania5,
        Self::Mania6,
        Self::Mania7,
        Self::O2Jam,
    ];
    pub fn name(self) -> &'static str {
        [
            "IIDX / BMS",
            "osu!mania 1K",
            "osu!mania 2K",
            "osu!mania 3K",
            "osu!mania 4K",
            "osu!mania 5K",
            "osu!mania 6K",
            "osu!mania 7K",
            "O2Jam 7K",
        ][self as usize]
    }
    pub fn keys(self) -> &'static [u8] {
        match self {
            Self::Iidx => b"ZSXDCFVAG",
            Self::Mania1 => b" ",
            Self::Mania2 => b"FJ",
            Self::Mania3 => b"F J",
            Self::Mania4 => b"DFJK",
            Self::Mania5 => b"DF JK",
            Self::Mania6 => b"SDFJKL",
            Self::Mania7 | Self::O2Jam => b"SDF JKL",
        }
    }
    pub fn lanes(self) -> usize {
        self.keys().len().min(7)
    }
    pub fn profile_id(self, source: &str) -> String {
        // Old local profiles contained unused joystick indices, not keyboard bindings.
        let source = if source == "local" {
            "focused-scan"
        } else {
            source
        };
        if self == Self::Iidx {
            source.to_owned()
        } else {
            format!("{self:?}/{source}")
        }
    }
    pub fn keyboard(self, focused: bool) -> [u16; 9] {
        let mut codes = [u16::MAX; 9];
        for (code, &key) in codes.iter_mut().zip(self.keys()) {
            *code = if cfg!(windows) && !focused {
                u16::from(key)
            } else {
                match key {
                    b'A' => 30,
                    b'S' => 31,
                    b'D' => 32,
                    b'F' => 33,
                    b'G' => 34,
                    b'J' => 36,
                    b'K' => 37,
                    b'L' => 38,
                    b'Z' => 44,
                    b'X' => 45,
                    b'C' => 46,
                    b'V' => 47,
                    b' ' => 57,
                    _ => unreachable!("known keyboard key"),
                }
            };
        }
        codes
    }
}
