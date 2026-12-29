//! `HnswRebuildOutcome`: what one HNSW rebuild attempt did.

/// What one HNSW rebuild attempt did for its model (SPEC B-13h).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum HnswRebuildOutcome {
    /// The attempt brought the model's HNSW lane up to its table read: it
    /// installed and persisted a graph, or, reading no float rows, dropped
    /// the resident graph and deleted the persisted rows.
    Applied,
    /// The attempt changed nothing: an open publish flip overlapped its
    /// reads, or a serving write, delete or invalidation of the model landed
    /// between its membership stamp and its install.
    Abandoned,
}
