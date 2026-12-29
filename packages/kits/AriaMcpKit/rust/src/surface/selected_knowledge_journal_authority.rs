use super::*;

/// The knowledge journal's authority for one call. `caller_binding` is the
/// identity the entry point chose: the server identity on the public lane,
/// the provider name on the first-party lane.
pub(super) struct SelectedKnowledgeJournalAuthority<'a> {
    pub(super) registry: &'a crate::estate_registry::EstateRegistry,
    pub(super) caller_binding: &'a str,
    pub(super) now_millis: i64,
    pub(super) maximum_sensitivity: locus_kit::adjectives::AdjectiveSensitivity,
    pub(super) live_grant_id: Option<Uuid>,
}
