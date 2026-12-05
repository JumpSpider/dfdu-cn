//! The action registry: every user action once, with its keys, label and group. Key handling,
//! the help and the command palette all read [`ACTIONS`], so a binding shown anywhere is the
//! binding that works. The keys are data here; a front end reads them as its input needs.

use dfdu_l10n::Lang;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Quit,
    Up,
    Down,
    PageUp,
    PageDown,
    HalfPageUp,
    HalfPageDown,
    First,
    Last,
    Open,
    Enter,
    Parent,
    GoTo,
    SortSize,
    SortName,
    SortItems,
    SortMtime,
    Resort,
    ToggleApparent,
    ToggleReferenced,
    ToggleHidden,
    Columns,
    ToggleTree,
    ExpandChain,
    CycleFold,
    Rescan,
    EnterMount,
    SkipStalled,
    Trash,
    DeletePermanent,
    Undo,
    Help,
    Errors,
    Close,
    ToggleMark,
    ClearMarks,
    RangeMark,
    MarkPattern,
    InvertMarks,
    CopyPath,
    OpenPath,
    Filter,
    Types,
    Details,
    FocusDetails,
    Palette,
    Debug,
    ViewFiles,
    ViewMap,
    ViewCleanup,
    ViewDupes,
    ViewLargest,
    PrevView,
    NextView,
    TickSuggested,
    DupesKeep,
    CompareAgain,
    CleanupFilter,
    CleanupCommand,
    TreemapDeeper,
    TreemapShallower,
    TreemapColor,
}

impl Action {
    /// Deletes, or puts back what was deleted: left out of a read-only browser.
    pub fn deletes(self) -> bool {
        matches!(self, Action::Trash | Action::DeletePermanent | Action::Undo)
    }

    /// Moves the cursor of the list: a range mark marks the rows it passes.
    pub fn moves(self) -> bool {
        matches!(
            self,
            Action::Up
                | Action::Down
                | Action::PageUp
                | Action::PageDown
                | Action::HalfPageUp
                | Action::HalfPageDown
                | Action::First
                | Action::Last
        )
    }

    /// The label of this action in `lang`: the English of [`ACTIONS`], or the Chinese below.
    /// The match is exhaustive, so an action without a Chinese label is a compile error.
    pub fn label_in(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => ACTIONS
                .iter()
                .find(|info| info.action == self)
                .map_or("", |info| info.label),
            Lang::ZhCn => match self {
                Action::Quit => "退出",
                Action::Up => "上移",
                Action::Down => "下移",
                Action::PageUp => "上一页",
                Action::PageDown => "下一页",
                Action::HalfPageUp => "上半页",
                Action::HalfPageDown => "下半页",
                Action::First => "首项",
                Action::Last => "末项",
                Action::Open => "打开目录（树形模式：展开）",
                Action::Enter => "打开目录（树形模式下也打开）",
                Action::Parent => "上级目录（树形模式：折叠）",
                Action::GoTo => "跳转到文件夹…",
                Action::SortSize => "按大小排序（再按一次：反向）",
                Action::SortName => "按名称排序（再按一次：反向）",
                Action::SortItems => "按项目数排序（再按一次：反向）",
                Action::SortMtime => "按修改时间排序（再按一次：反向）",
                Action::Resort => "立即重新排序",
                Action::ToggleApparent => "切换表观大小 / 磁盘占用",
                Action::ToggleReferenced => "切换 du 式磁盘占用（共享数据每文件只算一次）",
                Action::ToggleHidden => "隐藏或显示隐藏文件",
                Action::Columns => "列表列：项目数，再项目数+修改时间，再全不显示",
                Action::ToggleTree => "树形模式：就地展开目录",
                Action::ExpandChain => "树形模式：逐层展开最大的目录",
                Action::CycleFold => "树形模式：折叠 1% 以下，再 0.1% 以下，再全不折叠",
                Action::Rescan => "重新扫描选中的目录",
                Action::EnterMount => "扫描进入选中的挂载点（另一个文件系统）",
                Action::SkipStalled => "跳过无响应的目录",
                Action::Trash => "移入回收站",
                Action::DeletePermanent => "永久删除（输入 delete）",
                Action::Undo => "恢复最近移入回收站或暂存的内容",
                Action::Help => "按键",
                Action::Errors => "列出无法读取的条目并跳转",
                Action::Close => "关闭覆盖层、清除过滤，或返回文件视图",
                Action::ToggleMark => "标记或取消标记，然后下移",
                Action::ClearMarks => "全部取消：清除所有标记",
                Action::RangeMark => "范围标记：移动时标记经过的行（v 或 Esc 结束）",
                Action::MarkPattern => "按模式标记：本目录中匹配 glob 的名称",
                Action::InvertMarks => "反转本目录的标记（同标记窗格的 *）",
                Action::CopyPath => "复制选中路径（经终端，OSC 52）",
                Action::OpenPath => "在文件管理器中打开（文件：打开所在文件夹）",
                Action::Filter => "过滤本目录",
                Action::Types => "只显示某些类型的文件（视频、音频、.iso…）",
                Action::Details => "选中条目的详情",
                Action::FocusDetails => "移动焦点：列表、详情、标记窗格",
                Action::Palette => "命令面板",
                Action::Debug => "调试面板",
                Action::ViewFiles => "文件视图：本目录的条目",
                Action::ViewMap => "地图视图：本目录的树状图",
                Action::ViewCleanup => "清理视图：整个扫描中规则找到的内容",
                Action::ViewDupes => "重复视图：整个扫描中内容相同的文件",
                Action::ViewLargest => "最大视图：本目录下最大的文件",
                Action::PrevView => "上一个视图",
                Action::NextView => "下一个视图",
                Action::TickSuggested => "勾选清理或重复视图建议删除的项",
                Action::DupesKeep => "重复：更改保留哪一份",
                Action::CompareAgain => "重复：重新比较文件",
                Action::CleanupFilter => "清理：只显示更安全的级别，每次减一档",
                Action::CleanupCommand => "清理：执行该项自带的清理命令（先试运行）",
                Action::TreemapDeeper => "地图：下探一层",
                Action::TreemapShallower => "地图：上退一层",
                Action::TreemapColor => "地图：按分类、时间或顶层文件夹着色",
            },
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Group {
    Navigate,
    Sort,
    Display,
    Act,
    Panels,
    Global,
}

#[derive(Copy, Clone, Debug)]
pub struct ActionInfo {
    pub action: Action,
    /// The keys that run it, separated by spaces: a single character, a name (`↑`, `PgUp`,
    /// `Enter`, `Space`, `F1`) or `Ctrl-` and a letter. Empty for actions without a key.
    pub keys: &'static str,
    pub label: &'static str,
    pub group: Group,
}

const fn row(action: Action, keys: &'static str, label: &'static str, group: Group) -> ActionInfo {
    ActionInfo {
        action,
        keys,
        label,
        group,
    }
}

pub const ACTIONS: &[ActionInfo] = &[
    row(Action::Up, "↑ k", "move up", Group::Navigate),
    row(Action::Down, "↓ j", "move down", Group::Navigate),
    row(Action::PageUp, "PgUp", "page up", Group::Navigate),
    row(Action::PageDown, "PgDn", "page down", Group::Navigate),
    row(
        Action::HalfPageUp,
        "Ctrl-U",
        "half a page up",
        Group::Navigate,
    ),
    row(
        Action::HalfPageDown,
        "Ctrl-D",
        "half a page down",
        Group::Navigate,
    ),
    row(Action::First, "g Home", "first entry", Group::Navigate),
    row(Action::Last, "G End", "last entry", Group::Navigate),
    row(
        Action::Open,
        "→ l",
        "open directory (tree mode: expand it)",
        Group::Navigate,
    ),
    row(
        Action::Enter,
        "Enter",
        "open directory, even in tree mode",
        Group::Navigate,
    ),
    row(
        Action::Parent,
        "← h Backspace <",
        "parent directory (tree mode: collapse)",
        Group::Navigate,
    ),
    row(Action::GoTo, "Ctrl-G", "go to folder…", Group::Navigate),
    row(
        Action::SortSize,
        "s",
        "sort by size (again: reverse)",
        Group::Sort,
    ),
    row(
        Action::SortName,
        "n",
        "sort by name (again: reverse)",
        Group::Sort,
    ),
    row(
        Action::SortItems,
        "C",
        "sort by items (again: reverse)",
        Group::Sort,
    ),
    row(
        Action::SortMtime,
        "M",
        "sort by modification time (again: reverse)",
        Group::Sort,
    ),
    row(Action::Resort, "S", "re-sort now", Group::Sort),
    row(
        Action::ViewFiles,
        "1",
        "Files view: the entries of this directory",
        Group::Display,
    ),
    row(
        Action::ViewMap,
        "2",
        "Map view: this directory as a treemap",
        Group::Display,
    ),
    row(
        Action::ViewCleanup,
        "3",
        "Cleanup view: what the rules found in the whole scan",
        Group::Display,
    ),
    row(
        Action::ViewDupes,
        "4",
        "Duplicates view: identical files in the whole scan",
        Group::Display,
    ),
    row(
        Action::ViewLargest,
        "5",
        "Largest view: the largest files below this directory",
        Group::Display,
    ),
    row(Action::PrevView, "[", "previous view", Group::Display),
    row(Action::NextView, "]", "next view", Group::Display),
    row(
        Action::DupesKeep,
        "K",
        "duplicates: change which copy is kept",
        Group::Display,
    ),
    row(
        Action::CleanupFilter,
        "f",
        "cleanup: only the safer levels, one fewer each time",
        Group::Display,
    ),
    row(
        Action::TreemapDeeper,
        "+",
        "map: one level deeper",
        Group::Display,
    ),
    row(
        Action::TreemapShallower,
        "-",
        "map: one level less",
        Group::Display,
    ),
    row(
        Action::TreemapColor,
        "p",
        "map: colour by category, age or top folder",
        Group::Display,
    ),
    row(
        Action::ToggleApparent,
        "a",
        "toggle apparent size / disk usage",
        Group::Display,
    ),
    row(
        Action::ToggleReferenced,
        "u",
        "toggle disk usage like du (shared data once per file)",
        Group::Display,
    ),
    row(
        Action::ToggleHidden,
        "e",
        "hide or show hidden files",
        Group::Display,
    ),
    row(
        Action::Columns,
        "c",
        "list columns: items, then items and modified, then neither",
        Group::Display,
    ),
    row(
        Action::ToggleTree,
        "T",
        "tree mode: expand directories in place",
        Group::Display,
    ),
    row(
        Action::ExpandChain,
        "*",
        "tree mode: expand the largest, level by level",
        Group::Display,
    ),
    row(
        Action::CycleFold,
        "z",
        "tree mode: fold under 1%, then 0.1%, then none",
        Group::Display,
    ),
    row(
        Action::Rescan,
        "r",
        "rescan the selected directory",
        Group::Act,
    ),
    row(
        Action::EnterMount,
        "m",
        "scan into the selected mount (another filesystem)",
        Group::Act,
    ),
    row(
        Action::SkipStalled,
        "x",
        "skip directories that are not responding",
        Group::Act,
    ),
    row(
        Action::ToggleMark,
        "Space",
        "mark or unmark, then move down",
        Group::Act,
    ),
    row(
        Action::ClearMarks,
        "X",
        "untick all: clear every mark",
        Group::Act,
    ),
    row(
        Action::TickSuggested,
        "A",
        "tick what Cleanup or Duplicates suggests deleting",
        Group::Act,
    ),
    row(
        Action::CompareAgain,
        "R",
        "duplicates: compare the files again",
        Group::Act,
    ),
    row(
        Action::CleanupCommand,
        "N",
        "cleanup: the item's own cleanup command (dry run first)",
        Group::Act,
    ),
    row(
        Action::RangeMark,
        "v",
        "mark a range: moving marks every row passed (v or Esc ends)",
        Group::Act,
    ),
    row(
        Action::MarkPattern,
        "",
        "mark by pattern: names in this directory matching a glob",
        Group::Act,
    ),
    row(
        Action::InvertMarks,
        "",
        "invert the marks in this directory, as * does in the marks pane",
        Group::Act,
    ),
    row(
        Action::CopyPath,
        "y",
        "copy the selected path (through the terminal, OSC 52)",
        Group::Act,
    ),
    row(
        Action::OpenPath,
        "o",
        "open in the file manager (a file: its folder)",
        Group::Act,
    ),
    row(Action::Trash, "d", "move to Trash", Group::Act),
    row(
        Action::DeletePermanent,
        "D",
        "delete permanently (type delete)",
        Group::Act,
    ),
    row(
        Action::Undo,
        "U",
        "put back what was last moved to the Trash or staged",
        Group::Act,
    ),
    row(Action::Filter, "/", "filter this directory", Group::Panels),
    row(
        Action::Types,
        "t",
        "show only files of some types (video, audio, .iso...)",
        Group::Panels,
    ),
    row(
        Action::Details,
        "i",
        "details of the selected entry",
        Group::Panels,
    ),
    row(
        Action::FocusDetails,
        "Tab",
        "move focus: the list, the details, the marks pane",
        Group::Panels,
    ),
    row(
        Action::Errors,
        "!",
        "list what could not be read, and go to it",
        Group::Panels,
    ),
    row(Action::Help, "? F1", "keys", Group::Panels),
    row(
        Action::Palette,
        ": Ctrl-P",
        "command palette",
        Group::Panels,
    ),
    row(Action::Debug, "F12", "debug overlay", Group::Panels),
    row(
        Action::Close,
        "Esc",
        "close the overlay, clear the filter, or go back to Files",
        Group::Global,
    ),
    row(Action::Quit, "q Ctrl-C", "quit", Group::Global),
];

/// The actions of [`ACTIONS`] the browser offers: all of them, less those that delete when it is
/// `read_only`.
pub fn offered(read_only: bool) -> impl Iterator<Item = &'static ActionInfo> {
    ACTIONS
        .iter()
        .filter(move |info| !(read_only && info.action.deletes()))
}

/// An action offered that matches a search ([`search`]), with the matched characters of its
/// keys and of its label.
#[derive(Clone, Debug)]
pub struct Found {
    pub info: &'static ActionInfo,
    pub key_hits: Vec<u32>,
    pub label_hits: Vec<u32>,
}

/// The label of `info` as it shows now: the registry's English, or its Chinese in a Chinese
/// process ([`dfdu_l10n`]).
pub fn label(info: &ActionInfo) -> &'static str {
    match dfdu_l10n::lang() {
        Lang::En => info.label,
        Lang::ZhCn => info.action.label_in(Lang::ZhCn),
    }
}

/// The groups, in `groups` order, with the actions offered (as [`offered`]) that match `query`,
/// all of them for an empty one, in registry order. A query matches the keys and the label of
/// an action together; groups without a match are left out.
pub fn search(query: &str, read_only: bool, groups: &[Group]) -> Vec<(Group, Vec<Found>)> {
    search_lang(query, read_only, groups, Lang::En)
}

/// As [`search`], matching each action's label as it shows in `lang` (its keys too), so a
/// Chinese process finds its Chinese labels.
pub fn search_lang(
    query: &str,
    read_only: bool,
    groups: &[Group],
    lang: Lang,
) -> Vec<(Group, Vec<Found>)> {
    let mut fuzzy = crate::fuzzy::Fuzzy::new(query);
    let mut hits = Vec::new();
    groups
        .iter()
        .filter_map(|&group| {
            let found: Vec<Found> = offered(read_only)
                .filter(|info| info.group == group)
                .filter_map(|info| {
                    let keys = crate::fuzzy::char_pos(info.keys.chars().count());
                    let label = match lang {
                        Lang::En => info.label,
                        Lang::ZhCn => info.action.label_in(Lang::ZhCn),
                    };
                    fuzzy.indices(&format!("{}  {}", info.keys, label), &mut hits)?;
                    let (key_hits, label_hits): (Vec<u32>, Vec<u32>) =
                        hits.iter().partition(|&&i| i < keys);
                    Some(Found {
                        info,
                        key_hits,
                        label_hits: label_hits.iter().map(|i| i - keys - 2).collect(),
                    })
                })
                .collect();
            (!found.is_empty()).then_some((group, found))
        })
        .collect()
}

/// The first key of `a` in [`ACTIONS`]; empty for an action without a key.
pub fn first_key(a: Action) -> &'static str {
    ACTIONS
        .iter()
        .find(|info| info.action == a)
        .and_then(|info| info.keys.split_whitespace().next())
        .unwrap_or("")
}

/// Where `a` moves a cursor at `cursor` in a list of rows up to `last` that shows `page` rows,
/// as the list moves its own; `None` for an action that does not move it. The views with a
/// cursor of their own move theirs by it.
#[must_use]
pub fn cursor_after(a: Action, cursor: usize, last: usize, page: usize) -> Option<usize> {
    let half = (page / 2).max(1);
    Some(match a {
        Action::Up => cursor.saturating_sub(1),
        Action::Down => (cursor + 1).min(last),
        Action::PageUp => cursor.saturating_sub(page),
        Action::PageDown => (cursor + page).min(last),
        Action::HalfPageUp => cursor.saturating_sub(half),
        Action::HalfPageDown => (cursor + half).min(last),
        Action::First => 0,
        Action::Last => last,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_key_is_the_first_binding() {
        assert_eq!(first_key(Action::Up), "↑");
        assert_eq!(first_key(Action::Palette), ":");
        assert_eq!(first_key(Action::ClearMarks), "X");
        assert_eq!(first_key(Action::MarkPattern), "");
    }

    #[test]
    fn labels_match_the_registry_in_english_and_have_chinese() {
        assert_eq!(Action::Quit.label_in(Lang::En), "quit");
        assert_eq!(Action::Trash.label_in(Lang::En), "move to Trash");
        assert_eq!(
            Action::SortMtime.label_in(Lang::En),
            "sort by modification time (again: reverse)"
        );
        assert_eq!(Action::Quit.label_in(Lang::ZhCn), "退出");
        assert_eq!(Action::Trash.label_in(Lang::ZhCn), "移入回收站");
        assert_eq!(
            Action::DeletePermanent.label_in(Lang::ZhCn),
            "永久删除（输入 delete）"
        );
    }

    #[test]
    fn search_lang_matches_the_label_of_its_language() {
        let finds_quit = |rows: Vec<(Group, Vec<Found>)>| {
            rows.into_iter()
                .any(|(_, found)| found.iter().any(|f| f.info.action == Action::Quit))
        };
        // Each language's query finds Quit through that language's label only.
        assert!(finds_quit(search_lang(
            "quit",
            false,
            &[Group::Global],
            Lang::En
        )));
        assert!(!finds_quit(search_lang(
            "quit",
            false,
            &[Group::Global],
            Lang::ZhCn
        )));
        assert!(finds_quit(search_lang(
            "退出",
            false,
            &[Group::Global],
            Lang::ZhCn
        )));
        assert!(!finds_quit(search_lang(
            "退出",
            false,
            &[Group::Global],
            Lang::En
        )));
        // The plain search keeps matching the English labels.
        assert!(finds_quit(search("quit", false, &[Group::Global])));
    }

    #[test]
    fn a_read_only_browser_offers_no_action_that_deletes() {
        let all: Vec<Action> = offered(false).map(|info| info.action).collect();
        let read_only: Vec<Action> = offered(true).map(|info| info.action).collect();
        assert_eq!(all.len(), ACTIONS.len());
        assert_eq!(read_only.len(), all.len() - 3);
        assert!(read_only.iter().all(|a| !a.deletes()));
        assert!(all.contains(&Action::Undo) && !read_only.contains(&Action::Undo));
    }
}
