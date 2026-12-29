use super::*;

pub type EngineCheck = Arc<dyn Fn(Instant, &Path, &Path) -> Option<String> + Send + Sync>;
