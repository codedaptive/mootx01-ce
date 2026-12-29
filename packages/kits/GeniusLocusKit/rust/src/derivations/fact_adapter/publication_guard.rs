//! `FactDerivationAdapter` publication guard: the refusal and rank constants, the access
//! checks, and the guarded-row retry both publication routes run under.

use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;
use locus_kit::fact_derivation_binding::FactDerivationSourceGuard;
use locus_kit::kg_fact::KGFact;

use crate::derivations::{DerivationStore};
use super::guard_trace::{GuardTrace, GuardVerdict, STATE_MOVE_ATTEMPTS};
use super::{FactDerivationAdapter, STATE_FIELD_MASK};

impl FactDerivationAdapter {
    /// The per-source refusal a publication returns when the source's access
    /// adjectives or provenance changed between inference and publication. The
    /// fact duty counts it as that source's outcome, keeps its extraction debt
    /// and re-runs inference on a later pass; it never ends the batch.
    pub const SOURCE_CHANGED_DURING_EXTRACTION: &'static str = "source_changed_during_extraction";

    /// The quality rank this device's own publication carries when no
    /// qualified worker profile names one (every non-upgrade source). A peer
    /// result this device accepted at this rank or above may settle the source
    /// here (the fact duty's peer settle).
    pub const LOCAL_PUBLICATION_RANK: i64 = 1;

    /// The access half of the publication guard both closures share. The
    /// staged artifact carries the facts with the source's adjective bitmap
    /// (sensitivity, exportability, trust and the flag bits 24-27) and its
    /// provenance as inference saw them (`KGFact::normalized_for_source`; a
    /// re-stage may take only a new state field). Refuse
    /// when the source's identity or content kind changed, or when any of that
    /// access metadata changed since inference (a sensitivity, trust,
    /// exportability or provenance re-grade), so no artifact records a stale
    /// access policy. The state field (bits 0-5) is left out here: a source
    /// superseded or moved inside the active cluster during inference still
    /// publishes, re-staged from the guarded row (`guard_verdict`).
    fn source_unchanged_since_inference(guarded: &FactDerivationSourceGuard, source: &Drawer) -> bool {
        guarded.source_id == source.id && guarded.content_kind == source.content_kind().raw_value()
            && guarded.adjective_bitmap & !STATE_FIELD_MASK == source.adjective_bitmap & !STATE_FIELD_MASK
            && guarded.provenance == source.provenance
    }

    /// Two reads of one drawer agree on everything the guard protects except
    /// the state field: identity, the adjective bitmap outside bits 0-5 and the
    /// provenance bitmap.
    fn access_unchanged(fresh: &Drawer, source: &Drawer) -> bool {
        fresh.id == source.id
            && fresh.adjective_bitmap & !STATE_FIELD_MASK == source.adjective_bitmap & !STATE_FIELD_MASK
            && fresh.provenance == source.provenance
    }

    /// The whole guard: identity, content kind and access first, then the state
    /// field as both sides normalize it onto a fact
    /// (`KGFact::normalized_adjective_bitmap`).
    pub(super) fn guard_verdict(guarded: &FactDerivationSourceGuard, source: &Drawer) -> GuardVerdict {
        if !Self::source_unchanged_since_inference(guarded, source) { return GuardVerdict::SourceChanged; }
        if KGFact::normalized_adjective_bitmap(guarded.adjective_bitmap)
            != KGFact::normalized_adjective_bitmap(source.adjective_bitmap) { return GuardVerdict::StateMoved; }
        GuardVerdict::Passed
    }

    /// Runs `attempt` against the source, so the committed artifact is staged
    /// from the source row the publication transaction guarded. When the
    /// closure saw only the state field move, the drawer is re-read and the
    /// facts re-staged from it; when it saw an access or provenance change, the
    /// refusal surfaces as `SOURCE_CHANGED_DURING_EXTRACTION`. Any other
    /// failure is returned unchanged.
    ///
    /// The re-read is checked against `source`, the snapshot inference ran on,
    /// never adopted as a new baseline: it may differ only in the state field.
    /// Edited content or content kind returns `Ok(None)` (the stale-source skip
    /// a predicate miss gives); a changed access half or provenance is the
    /// source-change refusal.
    ///
    /// Every attempt's staged result is then discarded
    /// (`DerivationStore::discard_unaccepted`) unless an acceptance or a filed
    /// fact names it, so a declined, refused, failed, stale or out-selected
    /// publication leaves no staged result behind; a published one is kept. A
    /// discard that fails is reported to `on_discard_failure`, which the fact
    /// duty records so its next run retries it.
    pub(super) fn publishing_against_guarded_row(store: &Estate, derivations: &DerivationStore, source: &Drawer,
        on_discard_failure: Option<&dyn Fn(&str)>,
        mut attempt: impl FnMut(&Drawer, &GuardTrace) -> Result<Option<usize>, String>) -> Result<Option<usize>, String> {
        let mut current = source.clone();
        for _ in 0..STATE_MOVE_ATTEMPTS {
            let verdict = GuardTrace::new();
            let outcome = attempt(&current, &verdict);
            // The cleanup must not mask the attempt's own outcome (a refusal
            // stays a per-source refusal, a skip stays a skip), so a failed
            // discard is reported, never returned. Result identities include
            // the run's time, so only the reported id can ever discard this row.
            if let Some(staged) = verdict.staged() {
                if derivations.discard_unaccepted(&staged).is_err() {
                    if let Some(report) = on_discard_failure { report(&staged); }
                }
            }
            match outcome {
                Ok(published) => return Ok(published),
                Err(error) => match verdict.get() {
                    GuardVerdict::Passed => return Err(error),
                    GuardVerdict::SourceChanged => return Err(Self::SOURCE_CHANGED_DURING_EXTRACTION.into()),
                    GuardVerdict::StateMoved => match store.get_drawer(&source.id).map_err(|error|error.to_string())? {
                        Some(fresh) if fresh.content == source.content && fresh.content_kind() == source.content_kind() => {
                            if !Self::access_unchanged(&fresh, source) {
                                return Err(Self::SOURCE_CHANGED_DURING_EXTRACTION.into());
                            }
                            current = fresh;
                        }
                        _ => return Ok(None),
                    },
                },
            }
        }
        Err(Self::SOURCE_CHANGED_DURING_EXTRACTION.into())
    }
}
