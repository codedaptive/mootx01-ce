//! `GeniusLocusKitError`: Errors raised by the GeniusLocusKit composition surface.

use super::*;

/// Errors raised by the GeniusLocusKit composition surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeniusLocusKitError {
    /// Caller passed a manifest that violates the kit's preconditions.
    InvalidManifest { key: String, detail: String },

    /// A handle was used after the estate it referenced was closed, or a
    /// handle that was never issued by this coordinator was passed in.
    EstateNotOpen { estate_uuid: EstateUuid },

    /// An attempt to open an estate whose UUID matches one already in the
    /// registry. Estate UUIDs are immutable per spec § 7.7, so a duplicate
    /// is almost always the same database file being opened twice.
    DuplicateEstate { estate_uuid: EstateUuid },

    /// Caller asked for a fan-out region whose `low` exceeds its `high`.
    InvalidLatticeRegion { low: i64, high: i64 },

    /// `Estate::open` failed on the underlying store (bad manifest, layout
    /// mismatch, empty owner). Carries the textual cause.
    EstateOpenFailed { detail: String },

    /// A durable federating open requires the host's per-user identity folder.
    IdentityFolderRequired,

    /// An estate was referenced while it is quiesced and not accepting new work.
    EstateQuiesced { estate_uuid: EstateUuid },

    /// An underlying estate failure propagated out of a GLK provision or lifecycle
    /// operation.
    UnderlyingEstateFailure { reason: String },

    /// A cross-estate federated read was refused because the source estate
    /// holds no active, unexpired grant naming the requester as grantee.
    /// The `reason` distinguishes no-grant from expired-grant so callers can
    /// surface the appropriate message.
    CrossEstateReadRefused {
        source: uuid::Uuid,
        requester: uuid::Uuid,
        reason: FederatedReadRefusalReason,
    },

    /// `activate_fact_extractor` refused an extractor whose template library
    /// contradicts the template bits this estate has recorded (ADR-037): a
    /// recorded template moved to another bit, or a recorded bit passed to
    /// another template. Nothing was registered or activated.
    TemplateLibraryRefused(fact_extraction_kit::FactTemplateLibraryError),

    /// A fact batch was cancelled (`FactExtractionBatchWork::cancellation`)
    /// and stopped before its next source.
    Cancelled,

    /// `register_corpus` refused an engine that is not attached with the
    /// whole-content index unit. Nothing was registered or changed.
    CorpusModeViolation {
        mode: corpus_kit::CorpusOperatingMode,
        index_unit: corpus_kit::CorpusIndexUnitPolicy,
    },

    /// The kit's HLC generator refused a stamp: it stands at the top of its
    /// range, (i64::MAX, i32::MAX), with no representable successor. No stamp
    /// was minted and the generator is unchanged; the write that needed it was
    /// not made.
    CounterExhausted,

    /// A read-under-grant audit write was given a drawer id that is not a
    /// hyphenated UUID; nothing was written.
    MalformedDrawerId { drawer_id: String },

    /// `enqueue_duty` was given `DutyKind::RetrainBasis`, which only
    /// `enqueue_retrain_basis` queues, with a reason. Nothing was queued.
    RetrainBasisReasonRequired,
}
