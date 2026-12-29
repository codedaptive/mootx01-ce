use serde::{Deserialize, Serialize};

/// Conflict resolution policy applied at the receive boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictPolicy {
    /// Default. HLC on the incoming record vs HLC on the local row wins.
    LastWriterWinsByHLC,
    /// (event_id, hlc) compound key makes duplicate appends idempotent.
    /// Used for the audit log.
    AppendOnly,
    /// Receiver discards remote changes on conflict.
    LocalWins,
    /// Receiver overwrites local on conflict.
    RemoteWins,
    /// Per-column HLC last-writer-wins. See B-8 in CONVERGENCEKIT_SPEC.md.
    /// Serialises as "fieldLevelLWW".
    FieldLevelLWW,
}
