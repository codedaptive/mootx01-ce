use std::sync::Arc;

pub(crate) type SkipSummarySink = Arc<dyn Fn(&str) + Send + Sync>;
