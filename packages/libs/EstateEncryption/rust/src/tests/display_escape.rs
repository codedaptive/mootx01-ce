// codechi:test zut
//! `escaped_for_display` and `quoted_for_display`, and the one escape applied at construction.

use crate::*;
use super::support::*;
use crate::test_support::make_plaintext_estate;

// ─── Display escape ──────────────────────────────────────────────────────

/// Every vector of the display-escape contract, as (input, exact output).
/// Escape set: U+0000-U+001F, U+007F-U+009F, U+061C, U+200E, U+200F, U+2028,
/// U+2029, U+202A-U+202E, U+2066-U+2069. A backslash doubles; a member of the
/// set becomes `\u{XXXX}` with four uppercase hex digits; every other scalar is
/// copied unchanged. U+2028 and U+2029 are in the set because they break a
/// line as `\n` does. Every mismatch is reported in one run.
#[test]
fn escaped_for_display_matches_every_contract_vector() {
    let vectors: &[(&str, &str)] = &[
        ("plain_table", "plain_table"),
        ("", ""),
        ("a\\b", "a\\\\b"),
        ("x\u{1B}[31my", "x\\u{001B}[31my"),
        ("\u{0}", "\\u{0000}"),
        ("\t\n\r", "\\u{0009}\\u{000A}\\u{000D}"),
        ("\u{1F}\u{20}", "\\u{001F} "),
        ("\u{7E}\u{7F}\u{80}\u{9F}\u{A0}", "~\\u{007F}\\u{0080}\\u{009F}\u{A0}"),
        ("\u{61B}\u{61C}\u{61D}", "\u{61B}\\u{061C}\u{61D}"),
        ("\u{200D}\u{200E}\u{200F}\u{2010}", "\u{200D}\\u{200E}\\u{200F}\u{2010}"),
        (
            "\u{2027}\u{2028}\u{2029}\u{202A}\u{202E}\u{202F}",
            "\u{2027}\\u{2028}\\u{2029}\\u{202A}\\u{202E}\u{202F}",
        ),
        ("\u{2065}\u{2066}\u{2069}\u{206A}", "\u{2065}\\u{2066}\\u{2069}\u{206A}"),
        // "café 🦘" spelled with escapes so the composed and emoji code points
        // cannot be altered by an editor's normalisation.
        ("caf\u{E9} \u{1F998}", "caf\u{E9} \u{1F998}"),
        // The eight literal characters backslash, u, {, 0, 0, 1, B, }.
        ("\\u{001B}", "\\\\u{001B}"),
    ];
    let mismatches: Vec<String> = vectors
        .iter()
        .filter_map(|(input, expected)| {
            let got = escaped_for_display(input);
            (got != *expected).then(|| format!("{input:?}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

// ─── Quoted list entries (R-67) ───────────────────────────────────────────────

/// Every vector of the quoting contract, as (input, exact output). R-67: a list
/// joined into display text quotes each entry. An entry is
/// `escaped_for_display(text)` with every `"` replaced by `\"`, wrapped in `"`.
/// The only escapes that can appear are `\\`, `\"` and `\u{XXXX}`, so the output
/// is injective: two different inputs never quote to the same text.
#[test]
fn quoted_for_display_matches_every_contract_vector() {
    let vectors: &[(&str, &str)] = &[
        ("a", "\"a\""),
        ("", "\"\""),
        ("a=1 b", "\"a=1 b\""),
        ("say \"hi\"", "\"say \\\"hi\\\"\""),
        ("back\\slash", "\"back\\\\slash\""),
        // Two input characters, backslash and quote, become six output
        // characters: quote, three backslashes, quote, quote.
        ("\\\"", "\"\\\\\\\"\""),
        ("b\u{1B}", "\"b\\u{001B}\""),
        ("\u{202E}x", "\"\\u{202E}x\""),
        ("caf\u{E9}", "\"caf\u{E9}\""),
        ("index:i\u{1B}x", "\"index:i\\u{001B}x\""),
    ];
    let mismatches: Vec<String> = vectors
        .iter()
        .filter_map(|(input, expected)| {
            let got = quoted_for_display(input);
            (got != *expected).then(|| format!("{input:?}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

// ─── Escape once, at construction ────────────────────────────────────────

/// A table name holding ESC reaches the error through the one escape applied
/// at construction: step and detail are escaped, and `Display` adds nothing
/// more. Escaping twice would show `\\u{`.
#[test]
fn count_rows_escapes_a_missing_table_name_once() {
    let dir = tmp_dir("escape-count");
    let estate = make_plaintext_estate(&dir, 1);
    let conn = sqlite_open_v2(&estate, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    let err = count_rows(&conn, "x\u{1B}y").unwrap_err();
    match &err {
        MigrationError::Sqlite { step, detail } => {
            assert_eq!(step, "count x\\u{001B}y");
            assert!(detail.contains("x\\u{001B}y"), "{detail}");
            assert!(!detail.contains('\u{1B}'), "{detail:?}");
        }
        other => panic!("a missing table is a sqlite error: {other:?}"),
    }
    let shown = err.to_string();
    assert!(shown.contains("x\\u{001B}y"), "{shown}");
    assert!(!shown.contains('\u{1B}'), "{shown:?}");
    assert!(!shown.contains("\\\\u{"), "escaped twice: {shown}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `table_counts_description` sorts by the raw name, then quotes and escapes
/// each name as it formats `name=count` or `name=absent` (R-67). Sorting the
/// escaped text would reverse the first pair: a backslash (0x5C) sorts after
/// `A` (0x41), so the escaped U+0001 would land after `A`.
#[test]
fn table_counts_description_sorts_raw_names_then_escapes() {
    use std::collections::BTreeMap;
    let counts: BTreeMap<String, i64> =
        [("\u{1}z", 1), ("A", 2)].iter().map(|(k, v)| (k.to_string(), *v)).collect();
    let none: BTreeMap<String, i64> = BTreeMap::new();
    assert_eq!(
        table_counts_description(&counts, &none),
        "2 tables; differing: \"\\u{0001}z\"=1 \"A\"=2"
    );

    let empty: BTreeMap<String, i64> = BTreeMap::new();
    let versus: BTreeMap<String, i64> =
        [("b\u{1B}", 3)].iter().map(|(k, v)| (k.to_string(), *v)).collect();
    assert_eq!(
        table_counts_description(&empty, &versus),
        "0 tables; differing: \"b\\u{001B}\"=absent"
    );
}

/// A schema mismatch names each missing object with its entry quoted and
/// escaped (R-67), in source order, joined by one space. Both index names hold
/// an ESC, so each entry's escape is exercised, and the two entries exercise
/// the join. The copy count is the object count after the drops.
#[test]
fn schema_mismatch_escapes_each_missing_object() {
    let source = db_with_tables(
        "escape-schema",
        &[("t", 2), ("drawers", 1), ("kg_facts", 1), ("tunnels", 1), ("recall_trace", 1)],
    );
    sqlite_open_v2(&source, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap()
        .execute_batch("CREATE INDEX \"i\u{1B}x\" ON t(v); CREATE INDEX \"j\u{1B}y\" ON t(v);")
        .unwrap();
    let copy = source.with_file_name("copy.sqlite");
    export_encrypted_copy(&source, &copy, &KEY).unwrap();
    {
        let conn = open_raw(&copy, Some(&KEY)).unwrap();
        exec(&conn, "DROP INDEX \"i\u{1B}x\"; DROP INDEX \"j\u{1B}y\";", "drop indexes").unwrap();
    }
    match verify_encrypted_copy(&source, &copy, &KEY) {
        Err(MigrationError::VerificationFailed { source: source_text, copy: copy_text }) => {
            assert_eq!(
                source_text,
                "2 schema objects; missing from copy: \"index:i\\u{001B}x\" \"index:j\\u{001B}y\""
            );
            assert_eq!(copy_text, "0 schema objects");
        }
        other => panic!("a dropped index must fail verification: {other:?}"),
    }
    assert!(!copy.exists(), "a failed copy is removed");
}

/// The other side of the same list: an index only the copy holds. The source
/// has no schema objects, so its text is the bare count, and the copy's entry
/// is quoted and escaped after `not in source:` (R-67).
#[test]
fn schema_mismatch_escapes_each_extra_object_in_the_copy() {
    let source = db_with_tables(
        "escape-extra-schema",
        &[("t", 2), ("drawers", 1), ("kg_facts", 1), ("tunnels", 1), ("recall_trace", 1)],
    );
    let copy = source.with_file_name("copy.sqlite");
    export_encrypted_copy(&source, &copy, &KEY).unwrap();
    {
        let conn = open_raw(&copy, Some(&KEY)).unwrap();
        exec(&conn, "CREATE INDEX \"k\u{1B}z\" ON t(v);", "index").unwrap();
    }
    match verify_encrypted_copy(&source, &copy, &KEY) {
        Err(MigrationError::VerificationFailed { source: source_text, copy: copy_text }) => {
            assert_eq!(source_text, "0 schema objects");
            assert_eq!(copy_text, "1 schema objects; not in source: \"index:k\\u{001B}z\"");
        }
        other => panic!("an extra index in the copy must fail verification: {other:?}"),
    }
    assert!(!copy.exists(), "a failed copy is removed");
}
