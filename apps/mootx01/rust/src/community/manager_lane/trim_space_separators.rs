//! `trim_space_separators`: the whitespace the lane trims from a bearer
//! token.

/// `text` without leading and trailing tab (U+0009) and Unicode space
/// separators (general category Zs): the set Swift's
/// `CharacterSet.whitespaces` trims, so both ports read one bearer token
/// alike. Line breaks are not in the set.
pub(super) fn trim_space_separators(text: &str) -> &str {
    text.trim_matches(is_space_separator)
}

fn is_space_separator(character: char) -> bool {
    matches!(
        character,
        '\t' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
    )
}

#[cfg(test)] #[path = "trim_space_separators_tests.rs"] mod tests;
