use std::sync::Arc;
use super::{HostedSpanEncoder, ModelComputeUnit, ModelHostError};

/// Loads span encoder `model`, starting its ladder at the unit given.
pub type SpanEncoderLoader = Box<dyn Fn(&str, ModelComputeUnit) -> Result<Arc<dyn HostedSpanEncoder>, ModelHostError> + Send + Sync>;
