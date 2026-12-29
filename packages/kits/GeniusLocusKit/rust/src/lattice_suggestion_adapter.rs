//! Filing task identity, qualified profile and live source snapshot.
use crate::derivations::{DerivationIdentity, DerivationOutcome, DerivationSourceSnapshot,
    SourceRevision, WorkKey};
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScoreDisposition, LatticeScoreResult};
use locus_kit::drawer::Drawer;
use persistence_kit::{StorageRow, TypedValue};
use std::collections::BTreeSet;

mod lattice_score_policy;

pub use lattice_score_policy::LatticeScorePolicy;

pub struct LatticeSuggestionAdapter;
impl LatticeSuggestionAdapter {
    pub const TASK_ID: &'static str = "lattice-score";
    pub const SEMANTIC_RECIPE_ID: &'static str = "fdc-filing-review-v1";
    pub const SHAPE_ID: &'static str = "fdc.filing";
    /// The artifact's id in a result's refs. An id, not the format version:
    /// it stays `fdc-score-v1` while the format moves (`ARTIFACT_KIND`).
    pub const ARTIFACT_ID: &'static str = "fdc-score-v1";
    /// The score artifact's format: the `LatticeScoreResult` canonical bytes
    /// with every `rawScore` in Swift `JSONEncoder`'s number form
    /// (`DerivationIdentity::canonical_data_swift_numbers`; ruling Q2 B). A stored
    /// result of any other kind fails validation and its source is scored again.
    pub const ARTIFACT_KIND: &'static str = "fdc-score.v2";
    pub fn context(code: &str, parent_id: &str, adjective: i64, operational: i64) -> String {
        format!("fdc:{code}|parent:{parent_id}|adjective:{adjective}|operational:{operational}")
    }
    pub fn source_revision(estate_id: &str, source: &Drawer) -> SourceRevision {
        SourceRevision::new(estate_id, &source.id, DerivationIdentity::content_digest(&source.content),
            Self::context(&source.udc_code, &source.parent_node_id,
                source.adjective_bitmap, source.operational_bitmap))
    }
    pub fn work_key(revision: SourceRevision, policy: &LatticeScorePolicy) -> WorkKey {
        WorkKey::new(revision, Self::TASK_ID, Self::SEMANTIC_RECIPE_ID,
            &policy.catalog_id, &policy.policy_revision)
    }
    pub fn outcome(disposition: LatticeScoreDisposition, accepted_score: bool) -> DerivationOutcome {
        match disposition {
            LatticeScoreDisposition::Scored => if accepted_score { DerivationOutcome::CompleteWithResults }
                else { DerivationOutcome::FilteredNegative },
            LatticeScoreDisposition::Abstained => DerivationOutcome::FilteredNegative,
            LatticeScoreDisposition::Partial => DerivationOutcome::Partial,
            LatticeScoreDisposition::Unsupported => DerivationOutcome::Unsupported,
        }
    }
    pub fn eligible(adjective: i64, tombstoned: bool) -> bool {
        let state = adjective & 63; let sensitivity = (adjective >> 6) & 63;
        !tombstoned && state <= 3 && (sensitivity == 0 || sensitivity == 16)
    }
    pub fn snapshot(estate_id: &str, source_id: &str, row: &StorageRow) -> Option<DerivationSourceSnapshot> {
        let text = match row.get("content")? { TypedValue::Text(v) => v, _ => return None };
        let code = match row.get("udcCode")? { TypedValue::Text(v) => v, _ => return None };
        let parent = match row.get("parent_node_id")? { TypedValue::Text(v) => v, _ => return None };
        let adjective = match row.get("adjectiveBitmap")? { TypedValue::Int(v) | TypedValue::Bitmap(v) => *v, _ => return None };
        let operational = match row.get("operationalBitmap")? { TypedValue::Int(v) | TypedValue::Bitmap(v) => *v, _ => return None };
        let tombstoned = !matches!(row.get("tombstonedAt"), None | Some(TypedValue::Null));
        Some(DerivationSourceSnapshot::new(SourceRevision::new(estate_id, source_id,
            DerivationIdentity::content_digest(text), Self::context(code, parent, adjective, operational)),
            text, Self::eligible(adjective, tombstoned), true))
    }
    pub fn valid_score(score: &LatticeScoreResult, catalog: &LatticeLabelCatalog,
                       policy: &LatticeScorePolicy) -> bool {
        let known: BTreeSet<_> = catalog.labels.iter().map(|label| label.code.as_str()).collect();
        let ids: BTreeSet<_> = catalog.labels.iter().map(|label| label.label_id.as_str()).collect();
        let covered: BTreeSet<_> = score.coverage.covered_label_ids.iter().map(String::as_str).collect();
        policy.approves(score) && score.coverage.requested_labels == catalog.labels.len()
            && !score.coverage.input_truncated && covered == ids && !score.scores.is_empty()
            && score.scores.iter().all(|score| known.contains(score.code.as_str())
                && score.raw_score.is_finite() && (0.0..=1.0).contains(&score.raw_score))
    }
}
