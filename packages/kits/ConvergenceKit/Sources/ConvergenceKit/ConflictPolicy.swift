/// Conflict resolution policy applied at the receive boundary.
public enum ConflictPolicy: String, Sendable, Codable {
    /// Default. HLC on the incoming record vs HLC on the local row wins.
    case lastWriterWinsByHLC
    /// (eventID, hlc) compound key makes duplicate appends idempotent.
    /// Used for the audit log.
    case appendOnly
    /// Receiver discards remote changes on conflict.
    case localWins
    /// Receiver overwrites local on conflict.
    case remoteWins
    /// Per-column HLC last-writer-wins. Each column in the
    /// incoming record is applied only when its HLC is >= the locally
    /// stored per-column HLC. Column HLCs are wire-carried (never derived
    /// by the receiver). Tombstone HLC must be >= ALL local
    /// column HLCs for the delete to win (edit-beats-delete rule).
    /// See B-8 in CONVERGENCEKIT_SPEC.md and FieldLWW/ for implementation.
    case fieldLevelLWW
}
