// token_compaction/is_strippable_punct.rs
//
// `is_strippable_punct`.

pub(super) fn is_strippable_punct(c: char) -> bool {
    matches!(
        c,
        '.' | ',' | ';' | ':' | '!' | '?' | '"' | '\'' | '(' | ')' | '[' | ']'
            | '{' | '}' | '-' | '*' | '_' | '`'
    )
}
