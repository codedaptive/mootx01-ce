// fdc_semantic_ranker/features.rs — features, the hashed word, affix and bigram feature set of a text.

use super::{FNV_OFFSET, FNV_PRIME, MAXIMUM_FEATURES, MAXIMUM_TOKENS, STOP_WORDS};
use std::collections::BTreeSet;

pub(super) fn features(text: &str, dimension: usize) -> Vec<usize> {
    if dimension == 0 || !dimension.is_power_of_two() {
        return Vec::new();
    }
    let tokens = ascii_tokens(text);
    let mut values = BTreeSet::new();
    let mut previous: Option<Vec<u8>> = None;
    for token in tokens.into_iter().take(MAXIMUM_TOKENS) {
        if previous.as_ref() == Some(&token) {
            continue;
        }
        insert_feature(b"w:", &token, dimension, &mut values);
        for length in 3..=5 {
            if token.len() < length {
                continue;
            }
            let prefix = format!("p{length}:");
            let suffix = format!("s{length}:");
            insert_feature(prefix.as_bytes(), &token[..length], dimension, &mut values);
            insert_feature(
                suffix.as_bytes(),
                &token[token.len() - length..],
                dimension,
                &mut values,
            );
        }
        if let Some(previous_token) = &previous {
            let mut bigram = previous_token.clone();
            bigram.push(b'|');
            bigram.extend_from_slice(&token);
            insert_feature(b"b:", &bigram, dimension, &mut values);
        }
        previous = Some(token);
        if values.len() >= MAXIMUM_FEATURES {
            break;
        }
    }
    values.into_iter().take(MAXIMUM_FEATURES).collect()
}

fn ascii_tokens(text: &str) -> Vec<Vec<u8>> {
    let mut tokens = Vec::new();
    let mut current = Vec::new();
    for byte in text.as_bytes() {
        let value = match byte {
            b'A'..=b'Z' => Some(byte + 32),
            b'a'..=b'z' | b'0'..=b'9' => Some(*byte),
            _ => None,
        };
        if let Some(value) = value {
            current.push(value);
        } else if !current.is_empty() {
            append_token(&mut tokens, &mut current);
        }
    }
    if !current.is_empty() {
        append_token(&mut tokens, &mut current);
    }
    tokens
}

fn append_token(tokens: &mut Vec<Vec<u8>>, current: &mut Vec<u8>) {
    let token = std::mem::take(current);
    let is_stop_word = std::str::from_utf8(&token)
        .ok()
        .map(|value| STOP_WORDS.contains(&value))
        .unwrap_or(false);
    if !is_stop_word {
        tokens.push(token);
    }
}

fn insert_feature(prefix: &[u8], value: &[u8], dimension: usize, into: &mut BTreeSet<usize>) {
    let mut hash = FNV_OFFSET;
    for byte in prefix.iter().chain(value) {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    into.insert((hash as usize) & (dimension - 1));
}
