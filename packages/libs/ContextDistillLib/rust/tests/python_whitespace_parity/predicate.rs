// codechi:test zit
//! The whitespace predicate and `py_strip`.

use super::support::PYTHON_ISSPACE;

use context_distill_lib::python_text::{is_python_whitespace, py_strip};
use std::collections::BTreeSet;

/// Over every Unicode scalar value, the Rust predicate's
/// accepted set must equal Python's isspace set exactly, in both directions.
///
/// The four U+001C..U+001F code points are the cases this test exists to catch.
#[test]
fn r1_exhaustive_whitespace_set_equals_python_isspace() {
    let expected: BTreeSet<u32> = PYTHON_ISSPACE.iter().copied().collect();
    let mut actual: BTreeSet<u32> = BTreeSet::new();
    for cp in 0..=0x10FFFFu32 {
        if let Some(c) = char::from_u32(cp) {
            if is_python_whitespace(c) {
                actual.insert(cp);
            }
        }
    }
    let missing: Vec<String> = expected
        .difference(&actual)
        .map(|cp| format!("U+{cp:04X}"))
        .collect();
    let extra: Vec<String> = actual
        .difference(&expected)
        .map(|cp| format!("U+{cp:04X}"))
        .collect();
    assert_eq!(
        missing,
        Vec::<String>::new(),
        "accepted by Python isspace, rejected by is_python_whitespace"
    );
    assert_eq!(
        extra,
        Vec::<String>::new(),
        "accepted by is_python_whitespace, rejected by Python isspace"
    );
}

/// `py_strip` mirrors `str.strip()`, so U+001C and U+001F are stripped.
///
/// Python: `"\x1ca\x1f".strip()` == `"a"`.
#[test]
fn r57_py_strip_removes_c0_separators_1c_and_1f() {
    let chars: Vec<char> = "\u{1c}a\u{1f}".chars().collect();
    let stripped: String = py_strip(&chars).iter().collect();
    assert_eq!(stripped, "a");
}
