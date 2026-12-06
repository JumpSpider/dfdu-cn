//! Every literal key a `t!` or `tf!` call passes must have a Chinese entry.
//!
//! A key with no entry silently falls back to English at runtime; the Map view's empty
//! states stayed English that way. The scan reads `crates/*/src` and only sees literal keys:
//! keys picked at runtime (the help table) are out of reach here.

use std::fs;
use std::path::Path;

/// The keys the `t!` and `tf!` calls below `dir` receive, recursively.
fn keys_in(dir: &Path, keys: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            keys_in(&path, keys);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            keys_in_file(&path, keys);
        }
    }
}

/// The keys `path` passes to `t!` or `tf!`.
fn keys_in_file(path: &Path, keys: &mut Vec<String>) {
    let Ok(source) = fs::read_to_string(path) else {
        return;
    };
    let bytes = source.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        // `format!` and `assert!` end in `t!`; only a macro whose name starts at `i` counts.
        let previous = i.checked_sub(1).map(|j| bytes[j]);
        if previous.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_') {
            i += 1;
            continue;
        }
        let rest = &bytes[i..];
        let after = if rest.starts_with(b"tf!") {
            3
        } else if rest.starts_with(b"t!") {
            2
        } else {
            i += 1;
            continue;
        };
        let mut j = i + after;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j == bytes.len() || bytes[j] != b'(' {
            i += after;
            continue;
        }
        j += 1;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j == bytes.len() || bytes[j] != b'"' {
            i += after;
            continue;
        }
        j += 1;
        let start = j;
        while j < bytes.len() && bytes[j] != b'"' {
            j += 1;
        }
        keys.push(source[start..j].to_owned());
        i = j;
    }
}

#[test]
fn every_literal_key_has_a_chinese_entry() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut keys = Vec::new();
    for entry in fs::read_dir(&crates).expect("the workspace crates directory") {
        let src = entry.expect("a crate directory").path().join("src");
        if src.is_dir() {
            keys_in(&src, &mut keys);
        }
    }
    keys.sort();
    keys.dedup();
    let missing: Vec<&String> = keys
        .iter()
        .filter(|key| dfdu_l10n::zh_text(key).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "keys with no Chinese entry: {missing:?}"
    );
}
