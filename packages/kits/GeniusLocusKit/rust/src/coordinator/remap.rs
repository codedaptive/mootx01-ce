//! `remap`: Remap a LocusKit estate error to the verb surface's `VerbError`: a `NotSupported` (or
//! an `InvalidContent` whose message contains "not yet implemented") becomes
//! `NotSupportedByEstate`; a `DisciplineViolation` whose reason is exactly
//! `drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL` (LocusKit S-3, a drawer that was ever accepted)
//! becomes the typed `EverAcceptedRefused`; every other discipline violation becomes
//! `DisciplineViolation` with its raw belief states and display reason unchanged; a `Storage`
//! error becomes `UnderlyingStorageFailure` with its class.

use super::*;

/// Remap a LocusKit estate error to the verb surface's `VerbError`: a
/// `NotSupported` (or an
/// `InvalidContent` whose message contains "not yet implemented") becomes
/// `NotSupportedByEstate`; a `DisciplineViolation` whose reason is exactly
/// `drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL` (LocusKit S-3, a drawer that was ever
/// accepted) becomes the typed `EverAcceptedRefused`; every other discipline
/// violation becomes `DisciplineViolation` with its raw belief states and
/// display reason unchanged; a `Storage` error becomes `UnderlyingStorageFailure`
/// with the storage error's class and display text. Remaining errors become
/// `UnderlyingEstateFailure`.
/// `estate_for` surfaces `EstateNotOpen` before the verb body runs, so GLK
/// errors never reach this function.
///
/// When `estate_id` is non-empty, emits a `geniuslocus.estate.verb_error`
/// metric through IntellectusLib, except for the two errors that return before
/// the emission: `NotSupported`, and an `InvalidContent` whose detail says "not
/// yet implemented" (both map to `NotSupportedByEstate`). Callers that cannot
/// provide an estate id pass `""` (no metric emitted).
pub(crate) fn remap(verb: &str, estate_id: &str, error: LocusKitError) -> VerbError {
    // NotSupported is the canonical fail-loud path for a verb whose
    // dependency is unavailable. Mapped to NotSupportedByEstate so ARIA
    // callers get a clear, typed response rather than an opaque
    // UnderlyingEstateFailure.
    if let LocusKitError::NotSupported(_) = &error {
        return VerbError::NotSupportedByEstate {
            verb: verb.to_string(),
        };
    }
    if let LocusKitError::InvalidContent(detail) = &error {
        if detail.contains("not yet implemented") {
            return VerbError::NotSupportedByEstate {
                verb: verb.to_string(),
            };
        }
    }
    // Telemetry: emit verb_error at the estate boundary.
    // Only emit when the estate_id is known (i.e. the estate was open and
    // routing succeeded; EstateNotOpen is handled before remap is called).
    if !estate_id.is_empty() {
        let eid = estate_id.to_string();
        let v = verb.to_string();
        glk_emit!(metric_names::VERB_ERROR, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), eid);
            tags.insert("verb".to_string(), v);
            tags
        });
    }
    // S-3 (LOCUSKIT_SPEC § S-3): the reason is LocusKit's exported constant,
    // compared whole, so the refusal crosses the GLK boundary as a type and no
    // caller reads its text. Counted in the metric above.
    if let LocusKitError::DisciplineViolation { reason, .. } = &error {
        if reason == locus_kit::drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL {
            return VerbError::EverAcceptedRefused { verb: verb.to_string() };
        }
    }
    if let LocusKitError::DisciplineViolation { from, to, reason } = error {
        return VerbError::DisciplineViolation {
            verb: verb.to_string(),
            from,
            to,
            reason,
        };
    }
    // The class crosses the GLK boundary as a type, so no caller reads the text.
    // The reason is the storage error's own Display, without the
    // `DatabaseUnavailable: ` prefix LocusKitError's Display adds.
    if let LocusKitError::Storage(storage) = error {
        return VerbError::UnderlyingStorageFailure {
            verb: verb.to_string(),
            class: storage.error_class(),
            reason: storage.to_string(),
        };
    }
    VerbError::UnderlyingEstateFailure {
        verb: verb.to_string(),
        // Use Display (not Debug) so LocusKitError's human-readable description
        // surfaces rather than the internal Rust type chain. LocusKitError
        // implements Display (LocusKit error_display.rs).
        reason: format!("{error}"),
    }
}
