//! `StatsStore`'s topology snapshot writes: `write_topology_snapshot` and its bytes variant.

use std::collections::BTreeMap;

use persistence_kit::{Storage, TypedValue};

use super::epoch_to_iso8601::epoch_to_iso8601;
use super::{StatsStore, StatsStoreSchema};

impl StatsStore {
    // MARK: - Topology snapshot

    /// Write or replace the topology snapshot for `estate`.
    ///
    /// The autonomic governor calls this after each topology-recompute duty cycle.
    /// Uses `estate` as the PRIMARY KEY upsert conflict target — only one row per
    /// estate exists at any time (latest-wins, no history).
    ///
    /// `generated_at_secs` is the Unix timestamp (seconds) of when the governor
    /// produced the snapshot. Stored as ISO-8601 TEXT (schema timestamp invariant).
    /// No `SystemTime::now()` call inside the store (determinism rule).
    ///
    /// `payload` is the JSON-encoded ARIAGraphPayload string.
    ///
    /// `&str` guarantees valid UTF-8 at compile time. Callers holding raw bytes should
    /// use `write_topology_snapshot_bytes`, which converts lossily.
    ///
    /// `fingerprint` is the stable topology-inputs fingerprint (FNV-1a based,
    /// process independent) so a restarting governor can skip the full topology
    /// read when inputs are unchanged. `None` leaves the column null (e.g.
    /// callers that do not compute a fingerprint).
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (nothing is written), or the storage error of the upsert.
    pub fn write_topology_snapshot(
        &self,
        estate: &str,
        generated_at_secs: f64,
        payload: &str,
        fingerprint: Option<&str>,
    ) -> Result<(), persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        self.upsert_topology_snapshot(estate, generated_at_secs, payload, fingerprint)
    }

    /// Bytes variant of `write_topology_snapshot`. Accepts raw bytes and
    /// performs lossy UTF-8 conversion (invalid bytes → U+FFFD). Use when
    /// the caller cannot guarantee valid UTF-8 at compile time.
    ///
    /// # Errors
    ///
    /// Same as `write_topology_snapshot`: the not-open refusal (`NOT_OPEN_REASON`)
    /// unless the store is opened, or the storage error of the upsert.
    pub fn write_topology_snapshot_bytes(
        &self,
        estate: &str,
        generated_at_secs: f64,
        payload: &[u8],
        fingerprint: Option<&str>,
    ) -> Result<(), persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        self.upsert_topology_snapshot(
            estate,
            generated_at_secs,
            &String::from_utf8_lossy(payload),
            fingerprint,
        )
    }

    /// The upsert both public writes make, under the admission each took once: a
    /// `close()` that starts during the call waits for it rather than refusing it.
    fn upsert_topology_snapshot(
        &self,
        estate: &str,
        generated_at_secs: f64,
        payload: &str,
        fingerprint: Option<&str>,
    ) -> Result<(), persistence_kit::StorageError> {
        let rs = self.storage.row_store();
        let generated_at_iso = epoch_to_iso8601(generated_at_secs);
        let mut row = BTreeMap::new();
        row.insert(
            StatsStoreSchema::ESTATE_COLUMN.to_string(),
            TypedValue::Text(estate.to_string()),
        );
        // ISO-8601 TEXT per schema timestamp invariant.
        row.insert(
            StatsStoreSchema::GENERATED_AT_COLUMN.to_string(),
            TypedValue::Text(generated_at_iso),
        );
        row.insert(
            StatsStoreSchema::PAYLOAD_COLUMN.to_string(),
            TypedValue::Text(payload.to_string()),
        );
        row.insert(
            StatsStoreSchema::TOPOLOGY_FINGERPRINT_COLUMN.to_string(),
            match fingerprint {
                Some(fp) => TypedValue::Text(fp.to_string()),
                None => TypedValue::Null,
            },
        );
        rs.upsert(
            StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE,
            row,
            &[StatsStoreSchema::ESTATE_COLUMN.to_string()],
        )?;
        Ok(())
    }
}
