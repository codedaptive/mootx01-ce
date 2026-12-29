use std::sync::Arc;
use super::{HostedPairScorer, ModelComputeUnit, ModelHostError};

/// Loads pair scorer `model`, starting its ladder at the unit given.
pub type PairScorerLoader = Box<dyn Fn(&str, ModelComputeUnit) -> Result<Arc<dyn HostedPairScorer>, ModelHostError> + Send + Sync>;
