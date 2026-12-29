//! `WingLexiconBuildReport`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WingLexiconBuildReport {
    pub wing_id: String, pub old_generation: Option<String>, pub new_generation: Option<String>,
    pub covered: usize, pub completed: bool, pub reason: Option<String>,
}
