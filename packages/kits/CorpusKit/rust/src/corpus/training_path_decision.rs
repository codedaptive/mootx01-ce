// training_path_decision.rs: `TrainingPathDecision`, which path a retrain slot took.

use super::*;

/// Which path the engine took for a given retrain slot. Recorded per modelID in
/// `training_path_decisions` after each `train_trainable_slots` /
/// `Corpus::reindex` call. Reset at the start of each pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrainingPathDecision {
    /// Counts path: restored the basis from the persisted counts snapshot with
    /// NO outstanding delta to fold (empty pending set). Zero corpus reads.
    CountsRestore,
    /// Counts path: restored the basis from the persisted counts snapshot AND
    /// folded `folded` pending reference bodies into the restored counts before
    /// finalizing. Exactly `folded` `source.record()` calls were made.
    CountsDeltaFold { folded: usize },
    /// Corpus path: read every active chunk text and retrained from scratch.
    /// The inner value names why the counts path was not taken.
    Corpus(CorpusPathReason),
}
