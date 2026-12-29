//! LIKE fixture setup: the row values, the pattern vectors and the sorted-text reader.

use persistence_kit::TypedValue;

/// The text values every LIKE vector runs over. One per row; the expected
/// sets below name these values.
pub(super) const LIKE_ROWS: &[&str] = &[
    "abc", "aXc", "ac", "abbc", "a%c", "a_c", "ABC", "a\\c", "a\nc", "a!c", "Éa", "éa", "100%", "x",
];

/// LIKE vectors: (pattern, escape, the values it matches). One rule on every
/// backend: `_` is one character (newline included), `%` any run (newline
/// included), ASCII letters compare case-insensitively, every other character
/// exactly, and with an escape set the escape makes the next character literal
/// (checked before the wildcards; a dangling escape matches nothing).
pub(super) fn like_vectors() -> Vec<(&'static str, Option<char>, Vec<&'static str>)> {
    vec![
        ("a_c", None, vec!["a\nc", "a!c", "a%c", "ABC", "a\\c", "aXc", "a_c", "abc"]),
        ("a%c", None, vec!["a\nc", "a!c", "a%c", "ABC", "a\\c", "aXc", "a_c", "abbc", "abc", "ac"]),
        ("abc", None, vec!["ABC", "abc"]),
        ("É%", None, vec!["Éa"]),
        ("a\\c", None, vec!["a\\c"]),
        ("a!%c", Some('!'), vec!["a%c"]),
        ("a!_c", Some('!'), vec!["a_c"]),
        ("%!%", Some('!'), vec!["100%"]),
        ("%!%%", Some('!'), vec!["100%", "a%c"]),
        ("a!!c", Some('!'), vec!["a!c"]),
        ("abc!", Some('!'), vec![]),
        ("a_c", Some('_'), vec!["ac"]),
        ("A\\%C", Some('\\'), vec!["a%c"]),
    ]
}

pub(super) fn sorted_texts(rows: &[persistence_kit::StorageRow], column: &str) -> Vec<String> {
    let mut out: Vec<String> = rows
        .iter()
        .map(|r| match r.values.get(column) {
            Some(TypedValue::Text(t)) => t.clone(),
            other => panic!("{column} is not text: {other:?}"),
        })
        .collect();
    out.sort();
    out
}
