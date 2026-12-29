//! `V2KnowledgeJournalAdmission`: the selected-surface authority output.

use genius_locus_kit::EstateHandle;
use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

/// Selected-surface authority output.  Source visibility is represented only
/// by the supplied ceiling and the exportable-only flag; no caller-provided
/// estate ID grants access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2KnowledgeJournalAdmission {
    pub estate_id: Uuid,
    pub estate_handle: EstateHandle,
    pub caller_binding: String,
    pub maximum_sensitivity: AdjectiveSensitivity,
    /// When set, a fact, its source drawer, and each successor edge and
    /// successor drawer are visible only when their exportability is `Public`.
    /// The selected surface admits with `false`.
    pub exportable_only: bool,
    pub now_millis: i64,
    /// The id of the live grant that lifts `maximum_sensitivity`, or `None`
    /// when no grant is live. Only with one is a restricted or secret drawer
    /// a read serves audited first (`ReadGate`).
    pub live_grant_id: Option<Uuid>,
}
