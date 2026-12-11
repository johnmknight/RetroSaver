//! User settings: the table type that describes them, and where they live.
//!
//! Each screensaver declares its options as a table of `Def` rows. That
//! table is the single source of truth: the saver reads values through it,
//! and the settings dialog builds one control per row, so adding an option
//! means adding one row and reading it where it is used.
//!
//! Storage is the registry, under HKEY_CURRENT_USER, one DWORD per setting
//! in a key of the saver's own. That is the conventional home for a
//! screensaver's options: per-user, no file to lose, one key to clean up.

/// How a setting is edited in the dialog.
///
/// (Not `PartialEq`: comparing the function inside `Custom` would compare
/// addresses, which Rust rightly warns are not meaningful. Code that needs
/// to know which kind it has uses `matches!`.)
#[derive(Clone, Copy)]
pub enum Kind {
    Slider,
    Toggle,
    /// A slider whose readout is worded by the saver itself, for a value
    /// that is not simply a number and a unit: a zoom stored in tenths and
    /// shown with the distance it means, or a choice between named
    /// options where each position of the slider is one of them.
    Custom(fn(u32) -> String),
}

pub struct Def {
    /// Registry value name.
    pub key: &'static str,
    /// Label shown in the settings dialog.
    pub label: &'static str,
    pub kind: Kind,
    pub min: u32,
    pub max: u32,
    pub default: u32,
    /// Suffix for the readout, e.g. "%".
    pub unit: &'static str,
    /// If set, the readout shows this word instead of "0".
    pub zero_means: Option<&'static str>,
}

impl Def {
    /// The text shown beside a control, e.g. "35%", "Auto", "On", in the
    /// language in use (see i18n.rs): the words through `word.<English>`,
    /// numbers through the language's template for their unit.
    pub fn describe(&self, value: u32) -> String {
        let word = |english: &'static str| crate::i18n::tr(&format!("word.{english}"), english).to_string();
        match self.kind {
            Kind::Toggle => return word(if value != 0 { "On" } else { "Off" }),
            Kind::Custom(words) => return words(value),
            Kind::Slider => {}
        }
        match (value, self.zero_means) {
            (0, Some(english)) => word(english),
            _ => crate::i18n::with_unit(value, self.unit),
        }
    }
}

/// One saver's current values, indexed the same way as its `Def` table.
#[derive(Clone)]
pub struct Settings {
    defs: &'static [Def],
    registry_key: &'static str,
    values: Vec<u32>,
}

impl Settings {
    /// Every setting at its default.
    pub fn defaults(defs: &'static [Def], registry_key: &'static str) -> Settings {
        Settings {
            defs,
            registry_key,
            values: defs.iter().map(|d| d.default).collect(),
        }
    }

    pub fn get(&self, index: usize) -> u32 {
        self.values[index]
    }

    /// Store a value, forced into the setting's legal range. Everything that
    /// writes a setting goes through here, so a saver never has to defend
    /// against a hand-edited registry value of four billion.
    pub fn set(&mut self, index: usize, value: u32) {
        let def = &self.defs[index];
        self.values[index] = value.clamp(def.min, def.max);
    }
}

// ---------------------------------------------------------------------------
// Registry persistence
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod store {
    use super::{Def, Settings};
    use crate::wide;
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD,
    };

    impl Settings {
        /// Read saved settings. Anything missing or unreadable keeps its
        /// default, so a first run and a half-written key both just work.
        pub fn load(defs: &'static [Def], registry_key: &'static str) -> Settings {
            let mut settings = Settings::defaults(defs, registry_key);
            let subkey = wide(registry_key);
            for (index, def) in defs.iter().enumerate() {
                let name = wide(def.key);
                let mut data: u32 = 0;
                let mut size = std::mem::size_of::<u32>() as u32;
                // SAFETY: every pointer refers to a live local, and `size`
                // tells the API how many bytes `data` can hold.
                let status = unsafe {
                    RegGetValueW(
                        HKEY_CURRENT_USER,
                        subkey.as_ptr(),
                        name.as_ptr(),
                        RRF_RT_REG_DWORD,
                        std::ptr::null_mut(),
                        &mut data as *mut u32 as *mut _,
                        &mut size,
                    )
                };
                if status == 0 {
                    settings.set(index, data);
                }
            }
            settings
        }

        /// Write every setting. RegSetKeyValueW creates the key if needed.
        pub fn save(&self) {
            let subkey = wide(self.registry_key);
            for (index, def) in self.defs.iter().enumerate() {
                let name = wide(def.key);
                let data: u32 = self.get(index);
                // SAFETY: pointers refer to live locals; the size matches.
                unsafe {
                    RegSetKeyValueW(
                        HKEY_CURRENT_USER,
                        subkey.as_ptr(),
                        name.as_ptr(),
                        REG_DWORD,
                        &data as *const u32 as *const _,
                        std::mem::size_of::<u32>() as u32,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::savers;

    /// Every saver's table, so a bad row in any of them fails here.
    fn all_tables() -> Vec<&'static [Def]> {
        vec![savers::skyline::SPEC.defs, savers::orions::SPEC.defs, savers::storm::SPEC.defs,
             savers::gotham::SPEC.defs, savers::lunar::SPEC.defs, savers::xmas::SPEC.defs]
    }

    #[test]
    fn defaults_are_inside_their_own_limits() {
        for defs in all_tables() {
            for def in defs {
                assert!(def.min <= def.default && def.default <= def.max, "{}", def.key);
            }
        }
    }

    #[test]
    fn registry_value_names_are_unique_within_a_saver() {
        for defs in all_tables() {
            for (i, a) in defs.iter().enumerate() {
                for b in &defs[i + 1..] {
                    assert_ne!(a.key, b.key);
                }
            }
        }
    }

    #[test]
    fn set_clamps_out_of_range_values() {
        let spec = &savers::skyline::SPEC;
        let mut s = Settings::defaults(spec.defs, spec.registry_key);
        s.set(0, 4_000_000_000);
        assert_eq!(s.get(0), spec.defs[0].max);
        s.set(0, 0);
        assert_eq!(s.get(0), spec.defs[0].min);
    }

    #[test]
    fn describe_uses_words_for_special_values() {
        let slider = Def { key: "k", label: "l", kind: Kind::Slider, min: 0, max: 8,
                           default: 0, unit: " px", zero_means: Some("Auto") };
        assert_eq!(slider.describe(0), "Auto");
        assert_eq!(slider.describe(3), "3 px");
        let toggle = Def { key: "k", label: "l", kind: Kind::Toggle, min: 0, max: 1,
                           default: 1, unit: "", zero_means: None };
        assert_eq!(toggle.describe(1), "On");
        assert_eq!(toggle.describe(0), "Off");
        fn tenths(v: u32) -> String {
            format!("{:.1}x", v as f32 / 10.0)
        }
        let custom = Def { key: "k", label: "l", kind: Kind::Custom(tenths), min: 9, max: 100,
                           default: 19, unit: "", zero_means: None };
        assert_eq!(custom.describe(19), "1.9x");
    }
}
