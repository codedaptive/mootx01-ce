//! The `StatsStoreSchema` constants: table names, column names and well-known control keys.

use super::stats_store_schema::StatsStoreSchema;

impl StatsStoreSchema {
    // Table names

    /// Metric observations table.
    pub const METRIC_SAMPLES_TABLE: &'static str = "metric_samples";

    /// Topology events table.
    pub const EVENT_SAMPLES_TABLE: &'static str = "event_samples";

    /// Control table (key-value pairs: monitoring flag + retention metadata).
    pub const CONTROL_TABLE: &'static str = "control";

    // Shared column names

    /// TEXT (ISO-8601 UTC) — epoch-seconds ts from StatSample, encoded at boundary.
    pub const TS_COLUMN: &'static str = "ts";

    /// TEXT — consumer dropbox identifier.
    pub const DROPBOX_ID_COLUMN: &'static str = "dropbox_id";

    // metric_samples columns

    /// TEXT NOT NULL — dot-separated metric name.
    pub const NAME_COLUMN: &'static str = "name";

    /// REAL NOT NULL — measured quantity.
    pub const VALUE_COLUMN: &'static str = "value";

    /// TEXT NOT NULL — JSON-encoded tag map.
    pub const TAGS_COLUMN: &'static str = "tags";

    // event_samples columns

    /// TEXT NOT NULL — EventKind raw string: "capture" or "think".
    pub const KIND_COLUMN: &'static str = "kind";

    /// INTEGER NOT NULL — NounType ordinal.
    pub const NOUN_TYPE_COLUMN: &'static str = "noun_type";

    /// TEXT NOT NULL — row UUID string from the estate (substrate entity UUID).
    /// Named "estate_row_id" to avoid collision with the synthetic primary key "row_id".
    pub const ROW_ID_COLUMN: &'static str = "estate_row_id";

    /// TEXT NOT NULL — estate identifier string.
    pub const ESTATE_COLUMN: &'static str = "estate";

    // control table columns

    /// TEXT NOT NULL PRIMARY KEY — control key.
    pub const KEY_COLUMN: &'static str = "key";

    /// TEXT NOT NULL — control value.
    pub const CONTROL_VALUE_COLUMN: &'static str = "value";

    // Well-known control row keys

    /// Key for the global monitoring on/off flag. Value "1" = on, "0" = off.
    pub const MONITORING_KEY: &'static str = "monitoring";

    /// Key for the ISO-8601 timestamp of the last retention pass cutoff.
    pub const RETENTION_CUTOFF_KEY: &'static str = "retention_cutoff";

    /// Key for the monitoring source marker.
    ///
    /// Value "default" means the monitoring flag was set by the seed or
    /// one-time migration — the operator has NOT explicitly chosen a value, so a
    /// future migration is allowed to override it.
    /// Value "user" means the operator explicitly called `set_monitoring_enabled` and
    /// the migration MUST NOT revert that choice on re-open.
    /// Value "unknown" marks an off flag whose source is absent at open;
    /// the migration preserves that opt-out.
    pub const MONITORING_SOURCE_KEY: &'static str = "monitoring_source";

    // topology_snapshots table

    /// One row per estate. Latest-wins upsert via estate PRIMARY KEY.
    pub const TOPOLOGY_SNAPSHOTS_TABLE: &'static str = "topology_snapshots";

    /// TEXT NOT NULL — ISO-8601 UTC timestamp of when the governor produced the snapshot.
    pub const GENERATED_AT_COLUMN: &'static str = "generated_at";

    /// TEXT NOT NULL — JSON-encoded ARIAGraphPayload bytes. Served verbatim by /api/graph.
    pub const PAYLOAD_COLUMN: &'static str = "payload";

    /// TEXT NULL — stable topology-inputs fingerprint for the persisted snapshot.
    /// The autonomic governor writes this alongside the payload so that, on restart,
    /// it can compare the persisted fingerprint against freshly-computed topology
    /// inputs WITHOUT re-reading all drawers/tunnels/facts when nothing changed.
    /// Nullable: rows that predate the column, and snapshots written without a
    /// fingerprint, read back as None.
    pub const TOPOLOGY_FINGERPRINT_COLUMN: &'static str = "topology_fingerprint";
}
