//! One wholly-dirty table's source primary-key set, for reconciling the destination.

use std::collections::BTreeSet;

/// One wholly-dirty table: the source's complete primary-key set for it, so the
/// destination can be reconciled against the source inside the sync transaction.
///
/// Only the ENCODED keys are carried, not the rows — the upserts are already in
/// `IncrementalPayload::row_ops`, and all this pass needs is set membership.
pub(super) struct TableRescan {
    pub(super) table: String,
    pub(super) primary_key: Vec<String>,
    /// `DirtyKey::pk_encoded` for every row present in the source at snapshot
    /// time. A destination row whose encoding is absent from this set was
    /// removed at the source and is deleted at the destination.
    pub(super) source_pk_encodings: BTreeSet<String>,
}
