// TableRescan.swift
//
// Internal whole-table reconciliation type for the incremental sync transaction.

/// One wholly-dirty table: the source's complete primary-key set for it, so the
/// destination can be reconciled against the source inside the sync transaction.
///
/// Only the ENCODED keys are carried, not the rows — the upserts are already in
/// `IncrementalPayload.rowOps`, and all this pass needs is set membership.
struct TableRescan: Sendable {
    let table: String
    let primaryKey: [String]
    /// `DirtyKey.pkEncoded` for every row present in the source at snapshot
    /// time. A destination row whose encoding is absent from this set was
    /// removed at the source and is deleted at the destination.
    let sourcePKEncodings: Set<String>
}
