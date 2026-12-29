//! The mootai tests' shared helpers: argv builders, and the production text of
//! mootai.rs that serve_tests.rs searches.

pub(super) fn arguments(text: &str) -> Vec<String> { text.split_whitespace().map(String::from).collect() }

/// The words of an argv as given: an empty word stays a token.
pub(super) fn tokens(list: &[&str]) -> Vec<String> { list.iter().map(|word| word.to_string()).collect() }

/// The production text: mootai.rs up to its first `#[cfg(test)]`, the test
/// module declarations at its end. The tests' searches run on it alone, so the
/// literals in those tests cannot match themselves.
pub(super) fn production_source() -> &'static str {
    let source = include_str!("../mootai.rs");
    &source[..source.find("#[cfg(test)]").expect("mod tests follows the production text")]
}

/// The text of `fn serve` through the brace that closes it. That brace is the
/// first `\n}\n`: `serve` is a free function, and nested blocks are indented.
pub(super) fn serve_body(production: &str) -> &str {
    let start = production.find("fn serve<").expect("serve is in the production text");
    let end = start + production[start..].find("\n}\n").expect("serve closes at column 0") + "\n}".len();
    &production[start..end]
}
