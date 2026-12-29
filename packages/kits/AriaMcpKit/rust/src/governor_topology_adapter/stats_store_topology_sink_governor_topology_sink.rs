//! `StatsStoreTopologySink`'s `GovernorTopologySink` impl: the snapshot write and the three fallback reads.

use neuron_kit::governor_topology_sink::GovernorTopologySink;

use super::StatsStoreTopologySink;

impl GovernorTopologySink for StatsStoreTopologySink {
    fn write_topology_snapshot(
        &self,
        estate_id: &str,
        now_epoch_secs: f64,
        payload: &str,
        fingerprint: &str,
    ) -> Result<(), String> {
        self.store
            .write_topology_snapshot(estate_id, now_epoch_secs, payload, Some(fingerprint))
            .map_err(|e| format!("{e:?}"))
    }

    fn load_topology_fingerprint(&self, estate_id: &str) -> Option<String> {
        // A failed read is reported and maps to None: the governor then
        // recomputes once, as if nothing was persisted (no freeze, no spurious skip).
        match self.store.load_topology_fingerprint(estate_id) {
            Ok(fingerprint) => fingerprint,
            Err(e) => {
                (self.report)(&format!("aria-mcp: topology fingerprint read failed: {e:?}"));
                None
            }
        }
    }

    fn load_topology_snapshot(&self, estate_id: &str) -> Option<String> {
        // A failed read is reported and maps to None, as if no snapshot was stored.
        match self.store.latest_topology_snapshot(Some(estate_id)) {
            Ok(snapshot) => snapshot,
            Err(e) => {
                (self.report)(&format!("aria-mcp: topology snapshot read failed: {e:?}"));
                None
            }
        }
    }

    fn is_monitoring_enabled(&self) -> bool {
        // Fail open: a failed read must not freeze the topology duty. The
        // failure is reported; the gate answers "run it".
        match self.store.is_monitoring_enabled() {
            Ok(enabled) => enabled,
            Err(e) => {
                (self.report)(&format!("aria-mcp: topology monitoring gate read failed: {e:?}"));
                true
            }
        }
    }
}
