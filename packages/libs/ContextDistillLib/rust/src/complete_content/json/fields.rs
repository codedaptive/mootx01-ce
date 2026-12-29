//! The kind and name fields of one Swift declaration signature.

use crate::python_text::is_python_whitespace;

pub(super) fn fields(signature: &str) -> Option<(&str, &str)> {
    const MODS: &[&str] = &[
        "public",
        "private",
        "fileprivate",
        "internal",
        "open",
        "static",
        "class",
        "final",
        "mutating",
        "nonmutating",
        "override",
        "required",
        "convenience",
        "indirect",
        "lazy",
    ];
    const KINDS: &[&str] = &[
        "func",
        "let",
        "var",
        "enum",
        "init",
        "struct",
        "extension",
        "typealias",
        "actor",
        "protocol",
        "class",
    ];
    // Modifiers are consumed greedily, so `class` can be eaten as a modifier. Each modifier
    // boundary is kept, and the keyword is tried from the longest prefix back, so `class Foo`
    // still resolves to the class keyword.
    let mut positions = vec![0];
    let mut pos = 0;
    loop {
        let rem = &signature[pos..];
        let n = rem
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .map(char::len_utf8)
            .sum::<usize>();
        if n == 0 || !MODS.contains(&&rem[..n]) {
            break;
        }
        let after = &rem[n..];
        let ws = after
            .chars()
            .take_while(|c| is_python_whitespace(*c))
            .map(char::len_utf8)
            .sum::<usize>();
        if ws == 0 {
            break;
        }
        pos += n + ws;
        positions.push(pos);
    }
    for pos in positions.into_iter().rev() {
        let rem = &signature[pos..];
        for kind in KINDS {
            if let Some(tail) = rem.strip_prefix(kind) {
                if tail
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
                {
                    continue;
                }
                if *kind == "init" {
                    return Some((kind, ""));
                }
                let n = tail
                    .chars()
                    .take_while(|c| is_python_whitespace(*c))
                    .map(char::len_utf8)
                    .sum::<usize>();
                let rest = &tail[n..];
                if n > 0
                    && rest
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                {
                    let len = rest
                        .bytes()
                        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                        .count();
                    return Some((kind, &rest[..len]));
                }
                if *kind == "func" {
                    return Some((kind, ""));
                }
                return None;
            }
        }
    }
    None
}
