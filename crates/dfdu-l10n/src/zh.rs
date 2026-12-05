//! The static Chinese text, keyed by the id each call site passes to [`crate::t!`]. Keys are
//! `<area>.<thing>` (`help.group.navigate`, `col.size`, `confirm.trash`): an area is the
//! screen or feature the text shows on. A key with no entry here shows the English text.
//!
//! Entries are added with the batch that shows them; every key a `t!` call site uses has an
//! entry here.

/// The Chinese text of `key`, `None` when there is none.
pub(super) fn lookup(key: &str) -> Option<&'static str> {
    Some(match key {
        // Footer status of the session.
        "status.no_rules" => "无规则：清理视图需要分类",
        "status.dupes_stopped" => "重复：已停止比较",
        // The delete dialog's own status.
        "confirm.not_typed" => "未删除：输入 delete 以确认",
        "confirm.moving" => "正在移入回收站…",
        "confirm.staging" => "正在暂存…",
        "confirm.deleting" => "正在删除…",
        _ => return None,
    })
}
