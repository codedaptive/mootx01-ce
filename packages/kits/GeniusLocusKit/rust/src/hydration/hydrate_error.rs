// hydration/hydrate_error.rs — the errors of the GLK hydration path.
/// Errors from the GLK hydration path.
///
/// Each case carries its cause as text. `Replication` does not wrap
/// `ReplicationError`, which derives only `Debug + PartialEq` (no `Clone` or
/// `Eq`): owning it would prevent `HydrateError` from deriving `Clone + Eq`,
/// which callers need for test assertions and error comparisons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HydrateError {
    /// The replication primitive failed (schema gate, storage error).
    /// A layout-open failure is the refusal's display text (`open_refusal_text`);
    /// a row-snapshot failure spells out the `ReplicationError` case and its
    /// fields, since that type has no `Display`.
    Replication(String),
    /// Estate::open failed (manifest absent, malformed, or mismatched).
    Estate(String),
    /// Audit-trail reading failed during the audit-log feed step.
    AuditFeed(String),
    /// The coordinator rejected the estate (duplicate UUID).
    Coordinator(String),
}

impl std::fmt::Display for HydrateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Replication(s) => write!(f, "replication: {s}"),
            Self::Estate(s) => write!(f, "estate: {s}"),
            Self::AuditFeed(s) => write!(f, "audit_feed: {s}"),
            Self::Coordinator(s) => write!(f, "coordinator: {s}"),
        }
    }
}
