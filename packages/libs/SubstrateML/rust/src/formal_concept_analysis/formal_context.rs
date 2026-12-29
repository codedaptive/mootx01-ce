//! `FormalContext`: a materialized context stored as bitsets both ways.

use std::collections::HashMap;

use super::{FcaBitSet, FormalAttribute};

/// A materialized formal context: `row_count` rows × a deduplicated,
/// sorted attribute universe, stored as bitsets in both directions
/// (rows-per-attribute and attributes-per-row) so the two derivation
/// operators are plain word-wise intersections. Rows are addressed
/// by a context-local 0-based index; the estate wrapper
/// (CognitionKit `formal_concepts_recipe` / `FormalConcepts.swift`)
/// maps estate row identifiers (drawer IDs) to these indices.
pub struct FormalContext {
    /// The deduplicated attribute universe, ascending. Index in this
    /// vector is the attribute's bit position in row bitsets.
    pub(super) attributes: Vec<FormalAttribute>,
    /// Number of rows the context was materialized over.
    pub(super) row_count: usize,
    /// `attributes[i]` → bitset over rows carrying that attribute.
    pub(super) attribute_rows: Vec<FcaBitSet>,
    /// row → bitset over attribute indices that row carries.
    pub(super) row_attributes: Vec<FcaBitSet>,
    /// attribute → its index in `attributes` (closure-operator lookup).
    pub(super) attribute_index: HashMap<FormalAttribute, usize>,
}
