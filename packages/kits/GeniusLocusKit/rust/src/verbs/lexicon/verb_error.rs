// verb_error.rs: the GLK unified verb surface's error taxonomy.

use persistence_kit::StorageErrorClass;

use crate::verbs::frames::RowId;

/// Errors raised by the GeniusLocusKit unified verb surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerbError {
    /// An estate failure not covered by a dedicated variant. The associated
    /// reason is the underlying error's display text. A PersistenceKit storage
    /// failure that reaches `remap` is `UnderlyingStorageFailure` instead.
    UnderlyingEstateFailure { verb: String, reason: String },

    /// A PersistenceKit storage failure, carried with its class. Callers
    /// classify on `class`, never on `reason`, which is the storage error's
    /// display text.
    UnderlyingStorageFailure {
        verb: String,
        class: StorageErrorClass,
        reason: String,
    },

    /// The estate refused the verb under LocusKit's discipline rules.
    /// `from` and `to` are raw LocusKit belief-state values, preserved
    /// unchanged. `reason` is LocusKit's display text, not a classification
    /// key. LocusKit S-3's ever-accepted expunge refusal uses `EverAcceptedRefused`.
    DisciplineViolation {
        verb: String,
        from: i64,
        to: i64,
        reason: String,
    },

    /// The verb is part of the nine-verb vocabulary but the underlying
    /// estate does not implement it. All nine verbs reach a real Estate
    /// in the default estate; this variant is the generic dispatch
    /// error reserved for an estate type that omits a verb, surfaced by
    /// `remap` when the estate returns a `not yet implemented` stub.
    NotSupportedByEstate { verb: String },

    /// The combination of verb and noun is rejected by the §7.2
    /// acceptance matrix. Reserved for future per-verb runtime
    /// checks; currently only the matrix data lookup raises this.
    RejectedByLexicon { verb: String, noun: String },

    /// A reanchor frame supplied none of `to_room` or `to_lattice`
    /// (the only two targets supported at this Rust boundary; wing
    /// moves are not yet wired here).
    EmptyReanchor { row_id: RowId },

    /// An expunge frame had `confirmation = false`.
    ExpungeNotConfirmed { row_id: RowId },

    /// GLK's post-storage cross-kit vector-delete step failed after the
    /// LocusKit storage expunge succeeded. Raised by `expunge` when
    /// `Corpus::remove` or `VectorStore::delete_all_vectors` fails.
    ///
    /// Privacy contract (fail-closed): the LocusKit row is already tombstoned
    /// and its verbatim content is gone, but the vector embedding survived.
    /// The caller MUST treat this as an incomplete expunge and must NOT report
    /// the row as fully deleted. Silently swallowing this error leaves a
    /// semantic orphan (a recoverable embedding of content the user believed
    /// was irreversibly destroyed).
    CrossKitVectorDeleteFailed { row_id: RowId, reason: String },

    /// The estate refused the verb because the drawer was ever accepted
    /// (LOCUSKIT_SPEC § S-3): an expunge of a drawer that is
    /// accepted now, carries operational bit 31, or has an accepted state in
    /// its audit trail. Nothing was written. Raised by `remap` from
    /// LocusKit's `DisciplineViolation` whose reason is exactly
    /// `drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL`, so callers (the ARIA
    /// erase) branch on this variant, never on the refusal's text.
    EverAcceptedRefused { verb: String },
}
