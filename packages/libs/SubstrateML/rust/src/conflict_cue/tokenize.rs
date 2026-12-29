//! `tokenize`: the conflict screen's tokenizer contract.

/// Tokenize per the tokenizer contract: lowercase; maximal runs of
/// [a-z0-9.]; trim leading/trailing '.'; drop empties.
pub(crate) fn tokenize(s: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    for ch in s.to_lowercase().chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '.' {
            current.push(ch);
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
        .into_iter()
        .filter_map(|raw| {
            let t = raw.trim_matches('.');
            if t.is_empty() { None } else { Some(t.to_string()) }
        })
        .collect()
}
