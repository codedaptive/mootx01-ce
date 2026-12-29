use uuid::Uuid;

/// A dream request carries a caller-proposed cycle clock and an association
/// sweep mode in addition to the estate selector.  Both are optional, so a
/// caller may supply only `estate_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2DreamRequest {
    pub estate_id: Option<Uuid>,
    /// Caller-proposed cycle clock as milliseconds since epoch.  Parsed from
    /// an ISO 8601 UTC string; `None` when the argument is absent.  The
    /// authority enforces a 24-hour future ceiling before admitting the instant.
    pub now_millis: Option<i64>,
    /// Association sweep mode: `"all"` = full-estate pass
    /// (`DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE`), `"off"` = skip the sweep
    /// entirely, `None` = default cadence (`DEFAULT_PROBE_LIMIT`).
    pub associates: Option<String>,
}
