// lattice_scoring/lattice_suggestion.rs — LatticeSuggestion, one reviewable accepted filing score.

#[derive(Clone, Debug, PartialEq)]
pub struct LatticeSuggestion {
    pub result_id: String, pub source_id: String, pub source_revision_digest: String,
    pub work_key_digest: String, pub current_code: String, pub suggested_code: String,
    pub raw_score: f64, pub package_id: String, pub catalog_id: String, pub policy_profile_id: String,
}
