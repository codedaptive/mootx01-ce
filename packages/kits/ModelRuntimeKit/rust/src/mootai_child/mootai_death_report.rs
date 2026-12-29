use std::sync::Arc;
use crate::ModelPackageDescriptor;

/// Called once for each package whose request a crashed child held. Swift
/// twin: `MootAIChild`'s `onChildDeath`.
pub type MootAIDeathReport = Arc<dyn Fn(&ModelPackageDescriptor) + Send + Sync>;
