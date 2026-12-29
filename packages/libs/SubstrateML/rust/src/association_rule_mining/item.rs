//! `Item`: A single (field, value) item — one cell of a row's 6-bit field assignment, the unit
//! antecedents and consequents are made of.

/// A single (field, value) item — one cell of a row's 6-bit field
/// assignment, the unit antecedents and consequents are made of.
///
/// Ordering is on the packed key `(field << 8) | value`, mirroring
/// `CooccurrenceKey`'s packed ordering so rule emission order is
/// fully specified.
/// (The derived lexicographic `Ord` over `(field, value)` is the
/// same total order as `packed()`; `packed()` is kept as the
/// documented basis.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Item {
    pub field: u8,
    pub value: u8,
}
