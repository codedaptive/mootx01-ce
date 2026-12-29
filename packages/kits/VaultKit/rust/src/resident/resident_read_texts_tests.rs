// codechi:test zit
use std::collections::{HashMap, HashSet};

use crate::resident::memory_resident_vault_files::MemoryResidentVaultFiles;
use crate::resident::resident_read_texts::ResidentReadTexts;

#[test]
fn changed_since_read_compares_the_file_with_the_kept_text() {
    // (row, text read, text written after the read, file, changed)
    let rows: [(&str, Option<&str>, Option<&str>, Option<&str>, bool); 7] = [
        ("same text", Some("one"), None, Some("one"), false),
        ("different text", Some("one"), None, Some("two"), true),
        ("no text and no file", None, None, None, false),
        ("no text but a file", None, None, Some("one"), true),
        ("text but no file", Some("one"), None, None, false),
        ("written text replaces the read", Some("one"), Some("two"), Some("two"), false),
        ("written text, file still as read", Some("one"), Some("two"), Some("one"), true),
    ];
    for (row, read, written, file, changed) in rows {
        let files = MemoryResidentVaultFiles::new();
        if let Some(file) = file {
            files.put("a.md", file);
        }
        let mut texts = ResidentReadTexts::default();
        if let Some(read) = read {
            texts.record_reads(&HashMap::from([("a.md".to_owned(), read.to_owned())]));
        }
        if let Some(written) = written {
            texts.wrote("a.md".to_owned(), written.to_owned());
        }
        let expected: HashSet<String> = if changed { HashSet::from(["a.md".to_owned()]) } else { HashSet::new() };
        assert_eq!(texts.changed_since_read(&["a.md".to_owned()], &files), expected, "row: {row}");
    }
}

#[test]
fn skip_settle_forget_and_clear_mark_and_unmark_paths() {
    // (row, step applied after skipping a.md and b.md, a.md skipped, b.md skipped)
    let rows: [(&str, fn(&mut ResidentReadTexts), bool, bool); 5] = [
        ("skip only", |_| {}, true, true),
        ("settle a.md", |texts| texts.settle(&["a.md".to_owned()]), false, true),
        ("forget b.md", |texts| texts.forget("b.md"), true, false),
        ("clear", ResidentReadTexts::clear, false, false),
        ("settle an unskipped path", |texts| texts.settle(&["c.md".to_owned()]), true, true),
    ];
    for (row, step, a_skipped, b_skipped) in rows {
        let mut texts = ResidentReadTexts::default();
        texts.skip(["a.md".to_owned(), "b.md".to_owned()]);
        step(&mut texts);
        assert_eq!((texts.is_skipped("a.md"), texts.is_skipped("b.md")), (a_skipped, b_skipped), "row: {row}");
    }
}

#[test]
fn forget_and_clear_drop_the_kept_text() {
    // (row, step, a.md changed with its file still as written)
    let rows: [(&str, fn(&mut ResidentReadTexts), bool); 3] = [
        ("kept", |_| {}, false),
        ("forget a.md", |texts| texts.forget("a.md"), true),
        ("clear", ResidentReadTexts::clear, true),
    ];
    for (row, step, changed) in rows {
        let files = MemoryResidentVaultFiles::new();
        files.put("a.md", "one");
        let mut texts = ResidentReadTexts::default();
        texts.wrote("a.md".to_owned(), "one".to_owned());
        step(&mut texts);
        let expected: HashSet<String> = if changed { HashSet::from(["a.md".to_owned()]) } else { HashSet::new() };
        assert_eq!(texts.changed_since_read(&["a.md".to_owned()], &files), expected, "row: {row}");
    }
}
