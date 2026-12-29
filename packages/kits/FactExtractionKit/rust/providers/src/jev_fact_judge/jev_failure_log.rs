use super::JevJudgeFailure;
use std::sync::Arc;

/// Receives each request that fell back, with its failure (never the key).
pub type JevFailureLog = Arc<dyn Fn(&JevJudgeFailure) + Send + Sync>;
