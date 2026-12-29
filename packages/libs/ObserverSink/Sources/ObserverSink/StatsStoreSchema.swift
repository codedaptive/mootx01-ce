// StatsStoreSchema.swift
//
// Table, column and control-key name constants for the stats store.

/// Column and table name constants for the stats store.
/// Gathered here so typos produce compile errors rather than silent empty queries.
public enum StatsStoreSchema {

    // MARK: Table names

    /// Metric observations (name, value, tags-JSON, ts, dropbox_id).
    public static let metricSamplesTable = "metric_samples"

    /// Topology events (kind, noun_type, row_id, estate, ts, dropbox_id).
    public static let eventSamplesTable = "event_samples"

    /// Control table (key, value pairs — monitoring flag + retention metadata).
    public static let controlTable = "control"

    // MARK: Shared column names

    /// TEXT (ISO-8601 UTC) — epoch-seconds ts from StatSample, encoded at the store boundary.
    public static let tsColumn = "ts"

    /// TEXT — identifies the source consumer (dropbox) that produced this row.
    public static let dropboxIDColumn = "dropbox_id"

    // MARK: metric_samples columns

    /// TEXT NOT NULL — dot-separated metric name (e.g. "locus.capture.latency_ms").
    public static let nameColumn = "name"

    /// REAL NOT NULL — the measured quantity.
    public static let valueColumn = "value"

    /// TEXT NOT NULL — JSON-encoded tag map {"key":"value"}.
    public static let tagsColumn = "tags"

    // MARK: event_samples columns

    /// TEXT NOT NULL — EventKind raw string: "capture" or "think".
    public static let kindColumn = "kind"

    /// INTEGER NOT NULL — NounType ordinal from SubstrateTypes.
    public static let nounTypeColumn = "noun_type"

    /// TEXT NOT NULL — row UUID string from the estate (the substrate entity's own UUID).
    /// Named `estate_row_id` to avoid collision with the synthetic primary key `row_id`.
    public static let rowIDColumn = "estate_row_id"

    /// TEXT NOT NULL — estate identifier string.
    public static let estateColumn = "estate"

    // MARK: control table columns

    /// TEXT NOT NULL PRIMARY KEY — the control key (e.g. "monitoring").
    public static let keyColumn = "key"

    /// TEXT NOT NULL — the control value (e.g. "1" for on, "0" for off).
    public static let controlValueColumn = "value"

    // MARK: Well-known control row keys

    /// Key for the global monitoring on/off flag. Value "1" = on, "0" = off.
    public static let monitoringKey = "monitoring"

    /// Monitoring source: `open()` seeds "default" with a new flag, explicit choices record "user", and upgrades can mark "unknown".
    public static let monitoringSourceKey = "monitoring_source"

    /// Key for the timestamp of the last retention pass (ISO-8601 TEXT).
    /// Set to "1970-01-01T00:00:00.000Z" (epoch zero) on first open to
    /// indicate no retention has run yet.
    public static let retentionCutoffKey = "retention_cutoff"

    // MARK: topology_snapshots table

    /// The topology_snapshots table name. One row per estate; latest-wins upsert.
    public static let topologySnapshotsTable = "topology_snapshots"

    /// TEXT NOT NULL — ISO-8601 UTC timestamp of when the governor produced the snapshot.
    public static let generatedAtColumn = "generated_at"

    /// TEXT NOT NULL — JSON-encoded ARIAGraphPayload bytes. Served verbatim by /api/graph.
    public static let payloadColumn = "payload"

    /// TEXT NULL: stable topology-inputs fingerprint for the persisted snapshot.
    /// The autonomic governor writes this alongside the payload so that, on restart,
    /// it can compare the persisted fingerprint against freshly-computed topology
    /// inputs WITHOUT re-reading all drawers/tunnels/facts when nothing changed.
    /// The fingerprint is a process-independent stable hash (FNV-1a), never Swift's
    /// salted `hashValue`. Null on rows that predate the column; the governor treats
    /// null as "unknown" and recomputes once, then writes the fingerprint.
    public static let topologyFingerprintColumn = "topology_fingerprint"
}
