//! Inherent impl of `FormalContext`: `new`, the accessors and the derivation
//! operators.

use std::collections::{HashMap, HashSet};

use super::{FcaBitSet, FormalAttribute, FormalContext, RowId};

impl FormalContext {
    /// Materializes a context from per-row attribute sets. Row `i`
    /// of `rows` becomes `RowId` `i`. Duplicate attributes within a
    /// row are collapsed; the attribute universe is the sorted union
    /// across all rows.
    pub fn new(rows: &[Vec<FormalAttribute>]) -> Self {
        let row_count = rows.len();
        let mut universe: Vec<FormalAttribute> = rows
            .iter()
            .flatten()
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        universe.sort();

        let mut attribute_index: HashMap<FormalAttribute, usize> =
            HashMap::with_capacity(universe.len());
        for (i, attribute) in universe.iter().enumerate() {
            attribute_index.insert(attribute.clone(), i);
        }

        let mut attribute_rows = vec![FcaBitSet::new(row_count, false); universe.len()];
        let mut row_attributes = vec![FcaBitSet::new(universe.len(), false); row_count];
        for (row, row_attrs) in rows.iter().enumerate() {
            for attribute in row_attrs {
                // Indexing is safe: `universe` is the union of all
                // row attributes, so every attribute has an index.
                let a = attribute_index[attribute];
                attribute_rows[a].set(row);
                row_attributes[row].set(a);
            }
        }

        FormalContext {
            attributes: universe,
            row_count,
            attribute_rows,
            row_attributes,
            attribute_index,
        }
    }

    /// The deduplicated, sorted attribute universe.
    pub fn attributes(&self) -> &[FormalAttribute] {
        &self.attributes
    }

    /// Number of rows the context was materialized over.
    pub fn row_count(&self) -> usize {
        self.row_count
    }

    // -- Derivation operators --------------------------------------

    /// The extent of an intent: every row carrying *all* of the given
    /// attributes, ascending. Standard FCA semantics: the empty
    /// intent's extent is all rows; an attribute absent from the
    /// context constrains the extent to empty.
    pub fn extent(&self, intent: &[FormalAttribute]) -> Vec<RowId> {
        self.extent_bits(intent)
            .set_bits()
            .into_iter()
            .map(|b| b as RowId)
            .collect()
    }

    /// The intent of an extent: every attribute carried by *all* of
    /// the given rows, ascending. Standard FCA semantics: the empty
    /// extent's intent is all attributes. Row indices `>= row_count`
    /// never occur in engine output and are ignored here (they
    /// reference no row, so they cannot constrain the intersection).
    pub fn intent(&self, extent: &[RowId]) -> Vec<FormalAttribute> {
        let mut bits = FcaBitSet::new(self.attributes.len(), true);
        for &row in extent {
            if (row as usize) < self.row_count {
                bits.intersect(&self.row_attributes[row as usize]);
            }
        }
        bits.set_bits()
            .into_iter()
            .map(|a| self.attributes[a].clone())
            .collect()
    }

    /// The closure of an intent: `intent(extent(intent))` — the
    /// largest attribute set shared by exactly the rows the input
    /// selects. Idempotent: `closure(closure(x)) == closure(x)`.
    pub fn closure(&self, intent: &[FormalAttribute]) -> Vec<FormalAttribute> {
        let rows = self.extent_bits(intent);
        self.intent_attributes_of_row_bits(&rows)
    }

    // -- Internal bitset forms (shared by the miner) ----------------

    /// `extent` in bitset form, before the sorted-vector boundary.
    fn extent_bits(&self, intent: &[FormalAttribute]) -> FcaBitSet {
        let mut bits = FcaBitSet::new(self.row_count, true);
        for attribute in intent {
            match self.attribute_index.get(attribute) {
                Some(&a) => bits.intersect(&self.attribute_rows[a]),
                // Unknown attribute: no row carries it.
                None => return FcaBitSet::new(self.row_count, false),
            }
        }
        bits
    }

    /// Rows carrying the attribute at universe index `a` (the
    /// miner's single-attribute support source).
    pub(super) fn rows_bits_of_attribute(&self, a: usize) -> &FcaBitSet {
        &self.attribute_rows[a]
    }

    /// The intent (as sorted attributes) of a row bitset — the
    /// miner's closure step without re-deriving the extent.
    pub(super) fn intent_attributes_of_row_bits(&self, rows: &FcaBitSet) -> Vec<FormalAttribute> {
        let mut bits = FcaBitSet::new(self.attributes.len(), true);
        for row in rows.set_bits() {
            bits.intersect(&self.row_attributes[row]);
        }
        bits.set_bits()
            .into_iter()
            .map(|a| self.attributes[a].clone())
            .collect()
    }
}
