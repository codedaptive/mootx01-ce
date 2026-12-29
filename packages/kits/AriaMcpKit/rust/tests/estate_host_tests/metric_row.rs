//! `MetricRow`: one `Metric` sample of the estate under test.

use std::collections::HashMap;

/// One `Metric` sample of the estate under test: its tags, its value, and its
/// timestamp in epoch seconds.
#[derive(Debug)]
pub(super) struct MetricRow {
    pub(super) tags: HashMap<String, String>,
    pub(super) value: f64,
    pub(super) ts: f64,
}

impl MetricRow {
    /// The value of tag `key`. A missing tag reads `<missing>`, so an assertion
    /// that compares it fails with the tag's name in view.
    pub(super) fn tag(&self, key: &str) -> &str {
        self.tags.get(key).map_or("<missing>", String::as_str)
    }
}
