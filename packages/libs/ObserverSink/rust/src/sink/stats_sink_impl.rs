//! `impl StatsSink for PersistenceStatsSink`: `receive`, the flag check and the sample write.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use intellectus_lib::{StatSample, StatsSink};
use crate::store::StatsStore;

use super::log_line::log_line;
use super::PersistenceStatsSink;

impl StatsSink for PersistenceStatsSink {
    /// Deliver one sample to the store.
    ///
    /// Checks the store's monitoring flag row first. Inserts into the appropriate
    /// table only for `"1"`; an absent row or any other value drops silently.
    ///
    /// Never panics the substrate. A not-open refusal drops the sample and is
    /// logged once per condition; any other error drops the sample with one
    /// stderr line naming the failed step.
    fn receive(&self, sample: StatSample) {
        let monitoring_on = match self.store.is_monitoring_enabled() {
            Ok(v) => {
                // A successful read ends any refusal condition: the next refusal logs again.
                self.refusal_logged.store(false, Ordering::SeqCst);
                v
            }
            Err(e) if StatsStore::is_not_open_refusal(&e) => {
                self.note_not_open_refusal();
                return;
            }
            Err(e) => {
                // A failed flag read counts as off (safe default): the sample is dropped.
                log_line(format_args!("PersistenceStatsSink: monitoring flag read failed: {e:?}"));
                return;
            }
        };
        if !monitoring_on {
            return;
        }

        let result = match &sample {
            StatSample::Metric { name, value, tags, ts } => {
                // BTreeMap gives the store a deterministic tag key order.
                let btags: BTreeMap<String, String> = tags.iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                self.store.insert_metric(name, *value, &btags, *ts, &self.dropbox_id)
            }
            StatSample::Event { kind, noun_type, row_id, estate, ts } => {
                self.store.insert_event(
                    kind.as_str(),
                    *noun_type,
                    row_id,
                    estate,
                    *ts,
                    &self.dropbox_id,
                )
            }
        };

        match result {
            Ok(()) => {}
            // close() can land between the flag read and the insert.
            Err(e) if StatsStore::is_not_open_refusal(&e) => self.note_not_open_refusal(),
            Err(e) => log_line(format_args!("PersistenceStatsSink: store write failed: {e:?}")),
        }
    }
}
