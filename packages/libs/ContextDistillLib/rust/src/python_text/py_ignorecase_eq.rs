//! `py_ignorecase_eq`: one-scalar comparison under CPython `re.IGNORECASE`, which never
//! expands a scalar as `str.casefold` does.

/// Compare single scalars with CPython re.IGNORECASE, without full-fold expansion.
pub(crate) fn py_ignorecase_eq(a: char, b: char) -> bool {
    fn key(c: char) -> char {
        // CPython unicode_tolower uses the first scalar, including dotted I.
        // The additional equivalence classes are re._casefix._EXTRA_CASES;
        // unlike str.casefold, sharp s does not expand to two ASCII letters.
        match c.to_lowercase().next().unwrap_or(c) {
            '\u{0131}' => 'i',
            '\u{017F}' => 's',
            '\u{00B5}' => '\u{03BC}',
            '\u{0345}' | '\u{1FBE}' => '\u{03B9}',
            '\u{1FD3}' => '\u{0390}',
            '\u{1FE3}' => '\u{03B0}',
            '\u{03D0}' => '\u{03B2}',
            '\u{03D1}' => '\u{03B8}',
            '\u{03F5}' => '\u{03B5}',
            '\u{03F0}' => '\u{03BA}',
            '\u{03D6}' => '\u{03C0}',
            '\u{03F1}' => '\u{03C1}',
            '\u{03C2}' => '\u{03C3}',
            '\u{03D5}' => '\u{03C6}',
            '\u{1C80}' => '\u{0432}',
            '\u{1C81}' => '\u{0434}',
            '\u{1C82}' => '\u{043E}',
            '\u{1C83}' => '\u{0441}',
            '\u{1C84}' | '\u{1C85}' => '\u{0442}',
            '\u{1C86}' => '\u{044A}',
            '\u{1C87}' => '\u{0463}',
            '\u{1C88}' => '\u{A64B}',
            '\u{1E9B}' => '\u{1E61}',
            '\u{FB05}' => '\u{FB06}',
            lower => lower,
        }
    }
    a == b || key(a) == key(b)
}
