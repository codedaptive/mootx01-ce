//! `HnswMembershipStamp`: the HNSW membership state a rebuild or load reads under.

/// The HNSW membership state a rebuild or load reads under: the store-wide
/// and per-model membership epochs (SPEC B-13h install guard), taken before
/// its table read and compared under the lock at its install.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct HnswMembershipStamp {
    /// `HotState::hnsw_membership_epoch_all` when the stamp was taken.
    pub(super) all: u64,
    /// `HotState::hnsw_membership_epochs[model_id]` (0 when absent) when the
    /// stamp was taken.
    pub(super) model: u64,
}
