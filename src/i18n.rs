//! Translations: which language to show, and the words in it.
//!
//! WHICH LANGUAGE
//! --------------
//! The one Windows is displayed in (the first of the user's preferred UI
//! languages), if there is a translation for it; English otherwise. The
//! environment variable `RETROSAVER_LANGUAGE` (a code from `LANGUAGES`,
//! e.g. `de`) overrides that, which is how the tests and screenshots look
//! at every language without changing Windows.
//!
//! WHERE THE WORDS ARE
//! -------------------
//! One plain-text catalog per language in `lang/`, compiled into every
//! .scr (so nothing extra has to be installed). `lang/en.txt` is the source
//! and says how the files are laid out. Briefly:
//!
//! ```text
//! # a comment
//! key = value
//! key <<<
//! a value of several lines
//! >>>
//! ```
//!
//! A key missing from a translation falls back to English, and a key
//! missing from English falls back to the text written in the code, so a
//! half-finished translation shows a mixture, never a gap.
//!
//! Values may hold `{placeholders}`, filled in by `fill`. Numbers with a
//! fractional part are written with the language's own decimal mark
//! (`number.decimal`), so German shows 1,9 where English shows 1.9.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Every language there is a catalog for: (code, its name in itself, the
/// catalog). English first: it is the fallback for everything.
pub const LANGUAGES: [(&str, &str, &str); 11] = [
    ("en", "English", include_str!("../lang/en.txt")),
    ("zh-Hans", "简体中文", include_str!("../lang/zh-Hans.txt")),
    ("es", "Español", include_str!("../lang/es.txt")),
    ("ru", "Русский", include_str!("../lang/ru.txt")),
    ("pt-BR", "Português (Brasil)", include_str!("../lang/pt-BR.txt")),
    ("de", "Deutsch", include_str!("../lang/de.txt")),
    ("fr", "Français", include_str!("../lang/fr.txt")),
    ("ja", "日本語", include_str!("../lang/ja.txt")),
    ("ko", "한국어", include_str!("../lang/ko.txt")),
    ("pl", "Polski", include_str!("../lang/pl.txt")),
    ("it", "Italiano", include_str!("../lang/it.txt")),
];

/// The environment variable that chooses a language by hand.
pub const LANGUAGE_VARIABLE: &str = "RETROSAVER_LANGUAGE";

/// One language's words, by key.
pub type Catalog = HashMap<&'static str, &'static str>;

/// Read a catalog. Lines are `key = value`, or `key <<<` then lines up to
/// one that is exactly `>>>`; `#` starts a comment line, outside a block.
/// Anything else is ignored (a test checks there is nothing else).
pub fn parse(text: &'static str) -> Catalog {
    let mut catalog = Catalog::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(key) = trimmed.strip_suffix("<<<") {
            // A block: find where it ends, and take the text between as
            // one slice of the original, so it needs no copying.
            let start = lines.clone().next().map(|first| first.as_ptr() as usize - text.as_ptr() as usize);
            let mut end = start;
            for inner in lines.by_ref() {
                if inner.trim_end() == ">>>" {
                    break;
                }
                end = Some(inner.as_ptr() as usize - text.as_ptr() as usize + inner.len());
            }
            if let (Some(start), Some(end)) = (start, end) {
                catalog.insert(key.trim(), &text[start..end.max(start)]);
            }
        } else if let Some((key, value)) = trimmed.split_once(" = ") {
            catalog.insert(key.trim(), value.trim());
        }
    }
    catalog
}

/// Every catalog, read once.
fn catalogs() -> &'static HashMap<&'static str, Catalog> {
    static ALL: OnceLock<HashMap<&'static str, Catalog>> = OnceLock::new();
    ALL.get_or_init(|| LANGUAGES.iter().map(|&(code, _, text)| (code, parse(text))).collect())
}

/// One language's catalog (English for a code there is none for).
pub fn catalog(code: &str) -> &'static Catalog {
    catalogs().get(code).unwrap_or_else(|| &catalogs()["en"])
}

/// Match a language tag from Windows ("de-DE", "zh-CN", "pt-PT"...) to
/// one of `LANGUAGES`, or `None` if there is no translation for it.
pub fn match_tag(tag: &str) -> Option<&'static str> {
    let tag = tag.trim().to_ascii_lowercase();
    let primary = tag.split(['-', '_']).next().unwrap_or("");
    match primary {
        // Simplified Chinese only: Traditional Chinese (Taiwan, Hong Kong,
        // Macau) readers get English rather than a script that is not
        // theirs, until there is a Traditional translation.
        "zh" if ["-tw", "-hk", "-mo", "-hant"].iter().any(|t| tag.contains(t)) => None,
        "zh" => Some("zh-Hans"),
        // Brazilian Portuguese serves Portugal too.
        "pt" => Some("pt-BR"),
        other => LANGUAGES.iter().map(|l| l.0).find(|code| *code == other),
    }
}

/// The user's display languages, most preferred first, as Windows lists
/// them ("de-DE", then perhaps "en-US").
#[cfg(windows)]
fn windows_languages() -> Vec<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut count, mut size) = (0u32, 0u32);
    // SAFETY: the first call only asks for the size; the second gets a
    // buffer of exactly that many UTF-16 units.
    unsafe {
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size) == 0 || size == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u16; size as usize];
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buffer.as_mut_ptr(), &mut size) == 0 {
            return Vec::new();
        }
        // A list of null-terminated names, ended by an empty one.
        String::from_utf16_lossy(&buffer).split('\0').filter(|s| !s.is_empty()).map(str::to_string).collect()
    }
}

/// The language in use: chosen once, the first time anything is shown.
pub fn code() -> &'static str {
    static CODE: OnceLock<&'static str> = OnceLock::new();
    CODE.get_or_init(|| {
        if let Some(chosen) = std::env::var(LANGUAGE_VARIABLE).ok().and_then(|v| {
            LANGUAGES.iter().map(|l| l.0).find(|code| code.eq_ignore_ascii_case(v.trim())).or_else(|| match_tag(&v))
        }) {
            return chosen;
        }
        // The tests check the English text, whatever Windows is set to.
        if cfg!(test) {
            return "en";
        }
        #[cfg(windows)]
        for tag in windows_languages() {
            if let Some(code) = match_tag(&tag) {
                return code;
            }
        }
        "en"
    })
}

/// A word in the language in use, by key, falling back to English and then
/// to `fallback`.
pub fn tr(key: &str, fallback: &'static str) -> &'static str {
    tr_in(code(), key, fallback)
}

/// The same, in a given language (for the tests and tools).
pub fn tr_in(code: &str, key: &str, fallback: &'static str) -> &'static str {
    catalog(code).get(key).or_else(|| catalog("en").get(key)).copied().unwrap_or(fallback)
}

/// Is there a word for `key` at all (in the language in use or English)?
pub fn has(key: &str) -> bool {
    catalog(code()).contains_key(key) || catalog("en").contains_key(key)
}

/// Fill a template's `{name}`s.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (name, value) in values {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// A number with `places` decimals, written with the decimal mark of the
/// language in use.
pub fn decimal(value: f32, places: usize) -> String {
    decimal_in(code(), value, places)
}

pub fn decimal_in(code: &str, value: f32, places: usize) -> String {
    let text = format!("{value:.places$}");
    match tr_in(code, "number.decimal", ".") {
        "." => text,
        mark => text.replace('.', mark),
    }
}

/// A whole number with its unit, e.g. "40 s", "100%" or, in French,
/// "100 %": through the language's template for that unit
/// (`unit.<name>`), or plain `value` + `unit` when it has none.
pub fn with_unit(value: u32, unit: &str) -> String {
    let key = match unit.trim() {
        "" => return value.to_string(),
        "%" => "unit.percent",
        "s" => "unit.seconds",
        "min" => "unit.minutes",
        "px" => "unit.pixels",
        "/ min" => "unit.per_minute",
        _ => "",
    };
    if !key.is_empty() && has(key) {
        fill(tr(key, ""), &[("n", &value.to_string())])
    } else {
        format!("{value}{unit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_catalog_reads_lines_blocks_and_comments() {
        let c = parse("# comment\na.b = Hello\n\nblock <<<\n# Title\nline two\n>>>\nafter = x\n");
        assert_eq!(c["a.b"], "Hello");
        assert_eq!(c["block"], "# Title\nline two");
        assert_eq!(c["after"], "x");
        assert_eq!(c.len(), 3);
    }

    #[test]
    fn windows_tags_map_to_the_catalogs() {
        assert_eq!(match_tag("de-DE"), Some("de"));
        assert_eq!(match_tag("es-MX"), Some("es"));
        assert_eq!(match_tag("pt-PT"), Some("pt-BR"));
        assert_eq!(match_tag("zh-CN"), Some("zh-Hans"));
        assert_eq!(match_tag("zh-Hans-SG"), Some("zh-Hans"));
        assert_eq!(match_tag("zh-TW"), None);
        assert_eq!(match_tag("ja-JP"), Some("ja"));
        assert_eq!(match_tag("nl-NL"), None);
        assert_eq!(match_tag("en-GB"), Some("en"));
    }

    #[test]
    fn numbers_take_the_languages_decimal_mark() {
        assert_eq!(decimal_in("en", 1.9, 1), "1.9");
        assert_eq!(decimal_in("de", 1.9, 1), "1,9");
    }

    #[test]
    fn missing_words_fall_back_to_english_then_the_code() {
        assert_eq!(tr_in("de", "no.such.key", "fallback"), "fallback");
        assert_eq!(tr_in("xx", "dialog.ok", "?"), tr_in("en", "dialog.ok", "?"));
    }

    /// The placeholders in a value: `{n}`, `{file}` and so on.
    fn placeholders(value: &str) -> Vec<&str> {
        let mut found: Vec<&str> = value.match_indices('{').filter_map(|(i, _)| value[i..].find('}').map(|j| &value[i..i + j + 1])).collect();
        found.sort();
        found
    }

    #[test]
    fn every_translation_has_every_word_and_no_others() {
        let english = catalog("en");
        for &(code, _, text) in &LANGUAGES[1..] {
            let c = parse(text);
            for key in english.keys() {
                assert!(c.contains_key(key), "{code}: missing {key}");
            }
            for key in c.keys() {
                assert!(english.contains_key(key), "{code}: unknown key {key}");
            }
            for (key, value) in &c {
                assert_eq!(placeholders(value), placeholders(english[key]), "{code}: {key} has different placeholders");
                assert!(!value.trim().is_empty(), "{code}: {key} is empty");
            }
        }
    }

    #[test]
    fn every_line_of_every_catalog_means_something() {
        for &(code, _, text) in &LANGUAGES {
            let mut in_block = false;
            for (n, line) in text.lines().enumerate() {
                let t = line.trim();
                if in_block {
                    in_block = t != ">>>";
                    continue;
                }
                let ok = t.is_empty() || t.starts_with('#') || t.contains(" = ") || t.ends_with("<<<");
                assert!(ok, "{code} line {}: {line:?} is neither a key, a block nor a comment", n + 1);
                in_block = t.ends_with("<<<");
            }
            assert!(!in_block, "{code}: a block is never closed");
        }
    }
}
