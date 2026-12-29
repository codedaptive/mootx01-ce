use super::FactQualificationMode;

#[derive(Debug, Clone, PartialEq)]
pub struct FactQualificationPolicy {
    pub mode: FactQualificationMode,
    pub profile_id: String,
    pub qualified_for_filtering: bool,
    pub languages: Vec<String>,
    pub positive_threshold: f64,
    pub negative_threshold: f64,
}

impl FactQualificationPolicy {
    pub fn shadow(profile_id: impl Into<String>, languages: Vec<String>,
        positive_threshold: f64, negative_threshold: f64) -> Self {
        Self { mode: FactQualificationMode::Shadow, profile_id: profile_id.into(),
            qualified_for_filtering: false, languages, positive_threshold, negative_threshold }
    }
}
