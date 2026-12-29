// training_path_decisions.rs: `Corpus::training_path_decisions`, the last reindex pass's training-path decisions.

use super::*;

impl Corpus {
    /// Read-only snapshot of the training path decisions recorded on the last
    /// `reindex` pass (reset at the start of each pass). External tests read
    /// this to assert the BRANCH (CountsRestore / CountsDeltaFold / Corpus) taken
    /// for each provider, not only the resulting basis digest.
    pub fn training_path_decisions(&self) -> BTreeMap<String, TrainingPathDecision> {
        self.training_path_decisions
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}
