// `EstateAdminEntry`: one hosted estate as the read plane reflects it.

use serde::{Deserialize, Serialize};

/// One admin-hosted estate as reflected back into the read plane. Metadata only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstateAdminEntry {
    /// Estate UUID (string).
    #[serde(rename = "estateUUID")]
    pub estate_uuid: String,
    /// Display name from the manifest.
    #[serde(rename = "estateName")]
    pub estate_name: String,
    /// Composition kind raw value ("GLK" | "CorpusOnly" | "LocusOnly").
    pub kind: String,
    /// Backend raw value ("InMemory" | "SQLite" | "PostgreSQL" | "closed").
    /// InMemory is flagged volatile by the renderer; closed means no open estate.
    pub backend: String,
    /// Mount-state raw value ("mounted" | "quiesced" | "draining" | "unmounted" |
    /// "closed"). The daemon reports closed for an estate that is no longer open.
    #[serde(rename = "mountState")]
    pub mount_state: String,
    /// Daemon-reported EstateHost duty state ("notStarted" | "starting" | "running"
    /// | "stopped" | "unhosted"), passed through unchanged. Absent for local rows
    /// and daemon rows that omit the key; omitted on encode when absent.
    #[serde(rename = "dutyState", default, skip_serializing_if = "Option::is_none")]
    pub duty_state: Option<String>,
}
