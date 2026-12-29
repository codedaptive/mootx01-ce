use crate::skip_summary_sink::SkipSummarySink;
use std::sync::Arc;

pub(crate) struct SkipLog {
    table: String,
    skipped: usize,
    pairs: Vec<(String, String)>,
    first_out_of_range_timestamp: Option<String>,
    sink: SkipSummarySink,
}

impl SkipLog {
    pub(crate) fn new(table: &str) -> Self {
        Self::with_sink(table, Arc::new(|line| eprintln!("[persistence_kit] WARNING: {line}")))
    }

    pub(crate) fn with_sink(table: &str, sink: SkipSummarySink) -> Self {
        Self {
            table: table.to_owned(),
            skipped: 0,
            pairs: Vec::new(),
            first_out_of_range_timestamp: None,
            sink,
        }
    }

    pub(crate) fn record(&mut self, column: &str, failure: &str, out_of_range_timestamp: Option<&str>) {
        self.skipped += 1;
        if !self.pairs.iter().any(|(c, f)| c == column && f == failure) {
            self.pairs.push((column.to_owned(), failure.to_owned()));
        }
        if self.first_out_of_range_timestamp.is_none() {
            self.first_out_of_range_timestamp = out_of_range_timestamp.map(str::to_owned);
        }
    }

    pub(crate) fn summary(&self) -> Option<String> {
        if self.skipped == 0 {
            return None;
        }
        let pairs = self
            .pairs
            .iter()
            .map(|(column, failure)| format!("column '{column}': {failure}"))
            .collect::<Vec<_>>()
            .join("; ");
        let timestamp = self
            .first_out_of_range_timestamp
            .as_ref()
            .map(|text| format!("; first out-of-range timestamp: {text}"))
            .unwrap_or_default();
        Some(format!(
            "lenient scan skipped {} row(s) in table '{}': {pairs}{timestamp}",
            self.skipped, self.table
        ))
    }

    pub(crate) fn emit(&self) {
        if let Some(line) = self.summary() {
            (self.sink)(&line);
        }
    }
}
