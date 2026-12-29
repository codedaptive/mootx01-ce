//! `FormalAttribute`: one `(namespace, key, value)` attribute.

/// One typed attribute in the formal context: a `(namespace, key,
/// value)` triple. The derived `Ord` is lexicographic over the three
/// fields in declaration order, which fixes the deterministic attribute ordering
/// every other FCA guarantee builds on.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormalAttribute {
    pub namespace: String,
    pub key: String,
    pub value: String,
}
