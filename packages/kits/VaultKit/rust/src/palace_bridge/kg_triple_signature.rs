use crate::signature_key::signature_key;

/// A KG fact's dedup signature: subject, predicate, object and the palace
/// anchor, in that order, as one length-prefixed key.
///
/// The import builds it for each incoming triple and for each fact already in
/// the estate (with `dedup_anchor` as the anchor), so both sides compare on the
/// same bytes.
pub(super) fn kg_triple_signature(subject: &str, predicate: &str, object: &str, anchor: &str) -> String {
    signature_key(&[subject, predicate, object, anchor])
}

#[cfg(test)]
#[path = "kg_triple_signature_tests.rs"]
mod tests;
