//! compare_typed_values: the order over typed values within one variant, and between Uuid and Text.

use super::hlc_cmp::hlc_cmp;
use crate::types::TypedValue;

pub(super) fn compare_typed_values(a: &TypedValue, b: &TypedValue) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (TypedValue::Int(x), TypedValue::Int(y)) => Some(x.cmp(y)),
        (TypedValue::Bitmap(x), TypedValue::Bitmap(y)) => Some(x.cmp(y)),
        (TypedValue::Float(x), TypedValue::Float(y)) => x.partial_cmp(y),
        (TypedValue::Text(x), TypedValue::Text(y)) => Some(x.cmp(y)),
        (TypedValue::Bool(x), TypedValue::Bool(y)) => Some(x.cmp(y)),
        (TypedValue::Uuid(x), TypedValue::Uuid(y)) => Some(x.as_bytes().cmp(y.as_bytes())),
        // A Uuid against text compares as its stored uppercase text (see `stored_eq`).
        (TypedValue::Uuid(x), TypedValue::Text(y)) => Some(x.to_string().to_uppercase().as_str().cmp(y.as_str())),
        (TypedValue::Text(x), TypedValue::Uuid(y)) => Some(x.as_str().cmp(y.to_string().to_uppercase().as_str())),
        (TypedValue::Timestamp(x), TypedValue::Timestamp(y)) => Some(x.cmp(y)),
        (TypedValue::Hlc(x), TypedValue::Hlc(y)) => Some(hlc_cmp(x, y)),
        (TypedValue::Blob(x), TypedValue::Blob(y)) => {
            // Byte-wise lexicographic order, matching SQLite BLOB affinity ordering.
            // Equality predicates (`Eq`, `Neq`, `In`) go through `predicate_eq`,
            // whose `stored_eq` fallback compares Blobs by `TypedValue` equality;
            // this arm orders the range predicates on blob columns.
            Some(x.cmp(y))
        }
        (TypedValue::Json(x), TypedValue::Json(y)) => {
            // json is pre-encoded bytes; compare byte-wise, same as Blob.
            // Byte identity, not JSON semantic equivalence.
            Some(x.cmp(y))
        }
        (TypedValue::Fingerprint(x), TypedValue::Fingerprint(y)) => {
            // Block-wise compare in declaration order (block0 … block3 = bits 0–255).
            Some(
                x.block0.cmp(&y.block0)
                    .then(x.block1.cmp(&y.block1))
                    .then(x.block2.cmp(&y.block2))
                    .then(x.block3.cmp(&y.block3)),
            )
        }
        (TypedValue::Array(xs), TypedValue::Array(ys)) => {
            // Element-wise recursive compare; length is the tiebreak.
            // Returns None if any element pair is incomparable (mismatched variants),
            // propagating None upward consistent with the overall comparator contract.
            for (xe, ye) in xs.iter().zip(ys.iter()) {
                match compare_typed_values(xe, ye) {
                    Some(ord) if ord != std::cmp::Ordering::Equal => return Some(ord),
                    None => return None,
                    _ => {}
                }
            }
            Some(xs.len().cmp(&ys.len()))
        }
        _ => None,
    }
}
