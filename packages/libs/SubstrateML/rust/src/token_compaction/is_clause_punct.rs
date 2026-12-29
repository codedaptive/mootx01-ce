// token_compaction/is_clause_punct.rs
//
// `is_clause_punct`.

pub(super) fn is_clause_punct(c: char) -> bool {
    matches!(c, '.' | ',' | ';' | ':' | '!' | '?')
}
