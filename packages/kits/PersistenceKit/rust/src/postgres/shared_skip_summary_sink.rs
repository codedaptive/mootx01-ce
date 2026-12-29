use super::*;
use crate::skip_summary_sink::SkipSummarySink;

pub(super) type SharedSkipSummarySink = Arc<Mutex<Option<SkipSummarySink>>>;
