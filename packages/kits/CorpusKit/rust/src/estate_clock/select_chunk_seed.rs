// select_chunk_seed.rs: `select_chunk_seed`, the greatest persisted (physical, logical) row.

/// The seed for a storage instance's chunk clock: the greatest persisted
/// `(physical, logical)` row, or None for an empty estate. Pure; the node is not an
/// input.
///
/// Rows with negative physical time are dropped and a negative logical count clamps
/// to 0. A logical count above the packed field is kept as stored: the seeded
/// generator's next send carries past it, so the next stamp is still strictly after
/// every stored row (SPEC I-26).
pub(crate) fn select_chunk_seed(rows: impl IntoIterator<Item = (i64, i32)>) -> Option<(i64, i32)> {
    rows.into_iter()
        .filter(|(physical, _)| *physical >= 0)
        .map(|(physical, logical)| (physical, logical.max(0)))
        .max()
}
