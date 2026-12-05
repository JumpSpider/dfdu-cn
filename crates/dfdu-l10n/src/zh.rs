//! The static Chinese text, keyed by the id each call site passes to [`crate::t!`]. Keys are
//! `<area>.<thing>` (`help.group.navigate`, `col.size`, `confirm.trash`): an area is the
//! screen or feature the text shows on. A key with no entry here shows the English text.
//!
//! Entries are added with the batch that shows them; every key a `t!` call site uses has an
//! entry here.

/// The Chinese text of `key`, `None` when there is none.
pub(super) fn lookup(key: &str) -> Option<&'static str> {
    // Keys land with the batches that show them.
    let _ = key;
    None
}
