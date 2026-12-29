//! `DrawerInput`: one estate drawer as the review engine reads it.

/// A single estate drawer as provided by a vector file.
///
/// All fields are raw strings (ISO8601 timestamps remain as-is; string
/// comparison is valid for UTC ISO8601 and avoids a chrono dependency).
#[derive(Debug, Clone)]
pub struct DrawerInput {
    /// Raw drawer id as stored. Ids, fingerprints and ordering use it verbatim;
    /// duplicate-group `recordIDs` keep only ids that parse as a UUID.
    pub id: String,
    /// Optional subject label for the drawer's content.
    pub subject: Option<String>,
    /// Verbatim drawer content.
    pub content: String,
    /// ISO8601 UTC timestamp, e.g. "2026-08-23T08:00:00.000Z".
    pub filed_at: String,
    /// If present, the drawer is tombstoned and excluded from the session.
    pub tombstoned_at: Option<String>,
    /// Origin label written at capture time.
    ///
    /// System-origin drawers (prefixed "system:") are implementation artifacts —
    /// e.g. the "personal/capture" sentinel seeded by CommunityCaptureCoordinator
    /// when the estate has no rooms. They must be excluded from review sessions,
    /// actions, and duplicate detection.
    pub added_by: Option<String>,
}
