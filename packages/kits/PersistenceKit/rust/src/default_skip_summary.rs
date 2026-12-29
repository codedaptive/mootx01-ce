use crate::skip_log::SkipLog;
use crate::skip_summary_sink::SkipSummarySink;

pub(crate) fn emit_default_skip_summary(table: &str, column: &str, sink: Option<SkipSummarySink>) {
    let mut skip_log = match sink {
        Some(sink) => SkipLog::with_sink(table, sink),
        None => SkipLog::new(table),
    };
    skip_log.record(column, "value does not decode", None);
    skip_log.emit();
}
