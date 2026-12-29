//! `StatsStore`'s topology snapshot reads: `latest_topology_snapshot` and
//! `load_topology_fingerprint`.

use chrono::{DateTime, Utc};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

use super::{StatsStore, StatsStoreSchema};

impl StatsStore {
    /// Read the latest topology snapshot bytes for `estate`, or — with
    /// `None` — the newest snapshot across ALL estates (the moot-mgr
    /// dashboard's default "all estates" view reads without an estate key;
    /// the governor writes one row per estate). The newest `generated_at`
    /// wins; on equal instants the estate smallest in bytewise UTF-8 order of
    /// `estate` wins, matching Swift's `latestTopologySnapshot`, so the result
    /// does not depend on row order.
    ///
    /// Returns `None` when no snapshot has been written yet (governor has
    /// not completed its first duty cycle). The caller should return a
    /// `structurePending: true` response in this case.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (never `Ok(None)`), or the storage error of the query.
    pub fn latest_topology_snapshot(
        &self,
        estate: Option<&str>,
    ) -> Result<Option<String>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let predicate = estate.map(|est| {
            StoragePredicate::Eq(
                Column {
                    table: StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE.to_string(),
                    name: StatsStoreSchema::ESTATE_COLUMN.to_string(),
                },
                TypedValue::Text(est.to_string()),
            )
        });
        let rows = rs.query(
            StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE,
            predicate.as_ref(),
            &[],
            None,
            None,
        )?;
        // PRIMARY KEY lookup yields ≤1 row; the None-estate path compares the
        // decoded instants in memory, not the TEXT. SQLite decodes the TEXT
        // ISO-8601 column as Timestamp in epoch milliseconds, or returns an
        // error, so the Text arm is unreachable on SQLite; it is kept for other
        // engines and returns epoch milliseconds too, so both arms compare in
        // one unit. Unparseable text and an absent value sort oldest
        // (i64::MIN), as Swift's `generatedAtInstant` maps both to `.distantPast`.
        fn generated_at(row: &persistence_kit::StorageRow) -> i64 {
            match row.values.get(StatsStoreSchema::GENERATED_AT_COLUMN) {
                Some(TypedValue::Timestamp(ms)) => *ms,
                Some(TypedValue::Text(s)) => s
                    .parse::<DateTime<Utc>>()
                    .map(|dt| dt.timestamp_millis())
                    .unwrap_or(i64::MIN),
                _ => i64::MIN,
            }
        }
        // Equal instants: the estate smallest by bytewise UTF-8 (`str` Ord) wins.
        // The estate column is the PRIMARY KEY, so two text estates do not tie.
        // Missing or non-text estates sort after text estates on equal instants,
        // so a malformed estate cannot displace an identified one on a tie.
        fn row_estate(row: &persistence_kit::StorageRow) -> Option<&str> {
            match row.values.get(StatsStoreSchema::ESTATE_COLUMN) {
                Some(TypedValue::Text(s)) => Some(s.as_str()),
                _ => None,
            }
        }
        let newest = rows.iter().min_by(|a, b| {
            generated_at(b)
                .cmp(&generated_at(a))
                .then_with(|| row_estate(a).is_none().cmp(&row_estate(b).is_none()))
                .then_with(|| row_estate(a).cmp(&row_estate(b)))
        });
        if let Some(row) = newest {
            if let Some(TypedValue::Text(payload)) =
                row.values.get(StatsStoreSchema::PAYLOAD_COLUMN)
            {
                return Ok(Some(payload.clone()));
            }
        }
        Ok(None)
    }

    /// Read the persisted topology fingerprint for `estate`.
    ///
    /// The autonomic governor calls this once on startup so it can compare the
    /// persisted topology-inputs fingerprint against freshly-computed inputs and
    /// skip the full drawer/tunnel/fact read when they match. Returns `None` when
    /// no snapshot exists yet, when the row predates v3 (column null), or when a
    /// snapshot was written without a fingerprint.
    ///
    /// # Errors
    ///
    /// Returns the not-open refusal (`NOT_OPEN_REASON`) unless the store is
    /// opened (never `Ok(None)`), or the storage error of the query.
    pub fn load_topology_fingerprint(
        &self,
        estate: &str,
    ) -> Result<Option<String>, persistence_kit::StorageError> {
        let _admission = self.require_open()?;
        let rs = self.storage.row_store();
        let predicate = StoragePredicate::Eq(
            Column {
                table: StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE.to_string(),
                name: StatsStoreSchema::ESTATE_COLUMN.to_string(),
            },
            TypedValue::Text(estate.to_string()),
        );
        let rows = rs.query(
            StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE,
            Some(&predicate),
            &[],
            None,
            None,
        )?;
        // PRIMARY KEY lookup yields ≤1 row. The column is written as Text or Null;
        // any non-text representation (null, absent) yields None.
        if let Some(row) = rows.first() {
            if let Some(TypedValue::Text(fp)) =
                row.values.get(StatsStoreSchema::TOPOLOGY_FINGERPRINT_COLUMN)
            {
                return Ok(Some(fp.clone()));
            }
        }
        Ok(None)
    }
}
