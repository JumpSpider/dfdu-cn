//! The same frame in English and in Chinese: the labels the fork localises follow the process
//! language ([`dfdu_l10n`]), and the default frame stays the upstream English one.
//!
//! This test sets the process language, and the language is a process constant, so it must run
//! alone: the crate's lib tests run with `--test-threads=1` (the project's `mise run test`
//! configures this). [`LangGuard`] puts the previous language back even when the test panics.

use std::time::Instant;

use dfdu_l10n::Lang;

use super::{library_snap, render};
use crate::app::App;
use crate::theme::Theme;

/// Sets the process language and restores the previous one when dropped.
struct LangGuard(Lang);

impl LangGuard {
    fn set(lang: Lang) -> Self {
        let before = dfdu_l10n::lang();
        dfdu_l10n::set_lang(lang);
        LangGuard(before)
    }
}

impl Drop for LangGuard {
    fn drop(&mut self) {
        dfdu_l10n::set_lang(self.0);
    }
}

#[test]
fn the_same_frame_in_english_and_chinese() {
    let t0 = Instant::now();
    let mut app = App::new(Theme::no_color(), t0);
    app.refresh(library_snap(), t0);

    // The default frame is the upstream English one: tabs by name, columns by header.
    let en = render(&mut app, t0, 100, 24);
    assert!(
        en.contains("│ 1 Files │ 2 Map │ 3 Cleanup │ 4 Duplicates │ 5 Largest "),
        "{en}"
    );

    // The help overlay: group headings and action labels follow the language.
    crate::overlay::help::open(&mut app);
    let en_help = render(&mut app, t0, 100, 30);
    assert!(en_help.contains("Navigate"), "{en_help}");
    assert!(en_help.contains("move up"), "{en_help}");

    let _guard = LangGuard::set(Lang::ZhCn);
    // The buffer keeps a space for the second cell of every wide character, and `text` shows
    // it, so the Chinese frame reads `文 件`; the assertions compare without the spaces.
    let squeezed = |s: &str| s.chars().filter(|&c| c != ' ').collect::<String>();
    let zh = squeezed(&render(&mut app, t0, 100, 24));
    assert!(
        zh.contains(&squeezed("│ 1 文件 │ 2 地图 │ 3 清理 │ 4 重复 │ 5 最大 ")),
        "{zh}"
    );
    let zh_help = squeezed(&render(&mut app, t0, 100, 30));
    assert!(zh_help.contains(&squeezed("导航")), "{zh_help}");
    assert!(zh_help.contains(&squeezed("上移")), "{zh_help}");
}
