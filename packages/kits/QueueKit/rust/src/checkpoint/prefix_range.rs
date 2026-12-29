// prefix_range: a primary-key range predicate matching an id prefix.

use persistence_kit::{StoragePredicate as P, TypedValue as V};

use super::col;

/// `id >= prefix AND id < prefix_upper_bound`: a prefix match that stays a
/// plain range scan on the primary key (LIKE would need wildcard escaping for
/// `_` and `%` in ids). The upper bound is the prefix with its last unicode
/// scalar incremented.
pub(super) fn prefix_range(prefix: &str) -> P {
    let mut chars: Vec<char> = prefix.chars().collect();
    let next = chars.pop().and_then(|last| char::from_u32(last as u32 + 1));
    match next {
        Some(next) => {
            chars.push(next);
            P::And(vec![
                P::Gte(col("id"), V::Text(prefix.to_string())),
                P::Lt(col("id"), V::Text(chars.into_iter().collect())),
            ])
        }
        None => P::Gte(col("id"), V::Text(prefix.to_string())),
    }
}
