//! `FullRecordData`, the typed intermediate of the S3 full record.

use super::FullRecordTunnel;

/// Typed intermediate for the S3 full-record shape (§11.6).
/// The subject line is present only when subject is Some.
pub struct FullRecordData {
    pub id: String,
    pub room: String,
    pub wing: String,
    pub subject: Option<String>,
    pub filed_at: String,       // ISO-8601 with Z
    pub event_time: String,     // ISO-8601 with Z
    pub state: String,
    pub trust: String,
    pub sensitivity: String,
    pub exportability: String,
    pub confirmation: String,
    pub lineage_id: String,
    /// Confirmed-active tunnels only; capped at 50 in the renderer.
    pub tunnels: Vec<FullRecordTunnel>,
    pub content: String,
}
