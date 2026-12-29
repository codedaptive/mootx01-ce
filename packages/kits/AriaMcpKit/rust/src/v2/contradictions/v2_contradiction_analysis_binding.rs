use uuid::Uuid;

/// Binding retained with an analysis result. The authorization context must
/// change when caller visibility or authorization policy changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ContradictionAnalysisBinding {
    pub estate_id: Uuid,
    pub authorization_context: String,
    pub analysis_revision: String,
}
