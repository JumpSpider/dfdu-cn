//! The process language and the static text tables the fork shows Chinese text from.
//!
//! English is the default everywhere: [`lang`] is [`Lang::En`] until [`set_lang`] says
//! otherwise, and every lookup falls back to the English text its call site passes. The
//! language is a process constant: the browser sets it once at startup, from `--lang`,
//! `DFDU_LANG` or the POSIX locale variables, in that order.
//!
//! Text that belongs to an enum (`Action`, `View`, `Col`) is not looked up here: the crate
//! that owns it matches over the variants with a `*_in(lang)` method, so adding a variant
//! without a Chinese name is a compile error. [`t!`] is for the free strings: titles,
//! prompts, status lines.

use std::sync::atomic::{AtomicU8, Ordering};

mod zh;

/// A language dfdu can show text in.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum Lang {
    /// English: the upstream text, byte for byte.
    #[default]
    En,
    /// Simplified Chinese.
    ZhCn,
}

static LANG: AtomicU8 = AtomicU8::new(0);

/// Sets the language of the whole process. Call it once at startup, before anything shows
/// text.
pub fn set_lang(lang: Lang) {
    LANG.store(lang as u8, Ordering::Relaxed);
}

/// The language the process shows text in: what [`set_lang`] last set, English before that.
pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::ZhCn,
        _ => Lang::En,
    }
}

/// The variables that can name a language, in the order they win over each other.
const LANG_VARS: [&str; 4] = ["DFDU_LANG", "LC_ALL", "LC_MESSAGES", "LANG"];

/// The language a name stands for: `zh*` is Simplified Chinese, `en*` is English; case and
/// the `-`/`_` separator do not matter. `None` for anything else (`C`, `POSIX`, empty).
pub fn parse(name: &str) -> Option<Lang> {
    let name = name.trim().to_ascii_lowercase();
    if name.starts_with("zh") {
        Some(Lang::ZhCn)
    } else if name.starts_with("en") {
        Some(Lang::En)
    } else {
        None
    }
}

/// The language to start with: the first of [`LANG_VARS`] whose value parses, English
/// otherwise.
pub fn detect() -> Lang {
    detect_with(|name| std::env::var(name).ok())
}

/// [`detect`] reading each variable through `var`, for tests that must not touch the
/// process environment.
pub fn detect_with(var: impl Fn(&str) -> Option<String>) -> Lang {
    LANG_VARS
        .iter()
        .filter_map(|name| var(name).and_then(|value| parse(&value)))
        .next()
        .unwrap_or_default()
}

/// The text of `key` in the current language: the Chinese of [`zh`] when the language is
/// [`Lang::ZhCn`] and the table has the key, `en` otherwise.
pub fn t(key: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::En => en,
        Lang::ZhCn => zh_text(key).unwrap_or(en),
    }
}

/// [`t`] as a macro, for call sites that read better without it: `t!("help.group.navigate",
/// "Navigate")`. The result is `&'static str`; for the strings that carry numbers or names
/// use [`tf!`], whose template comes from the tables.
#[macro_export]
macro_rules! t {
    ($key:literal, $en:expr) => {
        $crate::t($key, $en)
    };
}

/// The text of `key` in the current language with each `{}` replaced by the next argument,
/// the way `format!` does with a literal template. [`t`] returns the text as it is; this is
/// for the strings that carry numbers or names. Placeholders are filled in order; a template
/// with fewer of them than arguments shows only as many as it has.
pub fn tf(key: &'static str, en: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    let template = t(key, en);
    let mut args = args.iter();
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = args.next() {
            out.push_str(&a.to_string());
        }
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

/// [`tf`] as a macro, shaped like `format!`: `tf!("confirm.entries", "{} entries", n)`.
#[macro_export]
macro_rules! tf {
    ($key:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        $crate::tf($key, $en, &[ $( &$arg ),* ])
    };
}

/// The Chinese text of `key`, `None` when the table has none: callers fall back to their
/// English.
pub fn zh_text(key: &str) -> Option<&'static str> {
    zh::lookup(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_var(entries: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            entries
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn parse_reads_the_language_of_a_name() {
        assert_eq!(parse("zh"), Some(Lang::ZhCn));
        assert_eq!(parse("ZH"), Some(Lang::ZhCn));
        assert_eq!(parse("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(parse("zh_CN"), Some(Lang::ZhCn));
        assert_eq!(parse(" zh "), Some(Lang::ZhCn));
        assert_eq!(parse("en"), Some(Lang::En));
        assert_eq!(parse("en-US"), Some(Lang::En));
        assert_eq!(parse("C"), None);
        assert_eq!(parse("POSIX"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn detect_takes_the_first_variable_that_parses() {
        let vars = fake_var(&[("DFDU_LANG", "zh-CN"), ("LC_ALL", "en"), ("LANG", "en")]);
        assert_eq!(detect_with(vars), Lang::ZhCn);
        let vars = fake_var(&[("DFDU_LANG", "C"), ("LC_ALL", "zh"), ("LANG", "en")]);
        assert_eq!(detect_with(vars), Lang::ZhCn);
        let vars = fake_var(&[("LC_MESSAGES", "zh_CN")]);
        assert_eq!(detect_with(vars), Lang::ZhCn);
        assert_eq!(detect_with(fake_var(&[])), Lang::En);
        assert_eq!(detect_with(fake_var(&[("LANG", "C")])), Lang::En);
    }

    #[test]
    fn the_process_language_switches_what_text_shows() {
        let before = lang();
        set_lang(Lang::ZhCn);
        assert_eq!(lang(), Lang::ZhCn);
        // A key the table has no entry for falls back to the English of the call site.
        assert_eq!(t("no.such.key", "english"), "english");
        // Placeholders are substituted in the Chinese template.
        let n = 3usize;
        assert_eq!(tf("confirm.entries", "{} entries", &[&n]), "3 个条目");
        set_lang(Lang::En);
        assert_eq!(lang(), Lang::En);
        assert_eq!(tf("confirm.entries", "{} entries", &[&n]), "3 entries");
        set_lang(before);
    }

    #[test]
    fn tf_replaces_each_placeholder_in_order() {
        let one = String::from("x");
        let two = 42;
        assert_eq!(
            tf("no.entry.key", "{}-{}-{}", &[&one, &two, &one]),
            "x-42-x"
        );
        assert_eq!(tf("no.entry.key", "{}", &[&one, &two]), "x");
        assert_eq!(tf("no.entry.key", "plain", &[]), "plain");
    }
}
