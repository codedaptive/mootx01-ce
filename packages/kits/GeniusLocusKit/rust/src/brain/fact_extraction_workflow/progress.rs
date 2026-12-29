// `Progress`'s behaviour: a new checkpoint, the one restart at byte zero, and
// whether it holds inference output.

use fact_extraction_kit::FactExtractionOutcome as Outcome;
use locus_kit::drawer::Drawer;

use super::{Progress, RestartScope};

impl Progress {
    /// The one way the duty restarts inference at byte zero for `drawer`.
    pub(super) fn restart(&mut self, scope: RestartScope, drawer: &Drawer, digest: &str, recipe: &str, maximum: usize, typed: bool) {
        let kept=std::mem::replace(self, Progress::new(drawer, digest.into(), recipe, maximum));
        if typed { self.typed=Some(crate::derivations::TypedFactProgress::default()); }
        self.lease_until=kept.lease_until; self.lease_token=kept.lease_token;
        if scope==RestartScope::SameWork {
            self.partial_passes=kept.partial_passes; self.next_attempt_at=kept.next_attempt_at;
            self.coordination_first_owed_at=kept.coordination_first_owed_at; self.source_change_refusals=kept.source_change_refusals;
        }
    }
    /// True while the checkpoint holds inference output that a later run
    /// could publish: a cursor past byte zero, staged facts, or candidates or
    /// coverage kept across a typed partial-pass retry (which rewinds the
    /// cursor but keeps them).
    pub(super) fn holds_inference_output(&self) -> bool {
        self.next_start > 0 || self.ready_to_publish || !self.candidates.is_empty()
            || self.typed.as_ref().is_some_and(|typed| !typed.candidates.is_empty() || !typed.covered_ranges.is_empty()
                || !typed.partial_ranges_by_shape.is_empty())
    }
    pub(super) fn new(drawer: &Drawer, digest: String, recipe: &str, maximum: usize) -> Self {
        Self {
            version: 1,
            source_id: drawer.id.clone(),
            source_digest: digest,
            recipe_id: recipe.into(),
            content_kind: drawer.content_kind().raw_value(),
            outcome: Outcome::Pending,
            next_start: 0,
            next_start_utf8_byte: 0,
            maximum_characters: maximum,
            ready_to_publish: false,
            partial_passes: 0,
            facts_filed_at: None,
            candidates: vec![],
            typed: None,
            rejected_candidates: 0,
            attempts: 0,
            malformed_attempts: 0,
            coordination_first_owed_at: None,
            next_attempt_at: 0.0,
            lease_until: 0.0,
            lease_token: String::new(),
            reason: String::new(),
            source_change_refusals: None,
            source_access: None,
            source_provenance: None,
        }
    }
}
