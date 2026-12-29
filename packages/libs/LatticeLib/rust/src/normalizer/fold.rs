// normalizer/fold.rs — fold: the compatibility fold over every scalar.

use super::fold_scalar;

/// Folds every scalar of `input` through the compatibility subset and
/// concatenates the replacements in order. Unmapped scalars pass through.
pub fn fold(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match fold_scalar(ch as u32) {
            Some(rep) => out.push_str(&rep),
            None => out.push(ch),
        }
    }
    out
}
