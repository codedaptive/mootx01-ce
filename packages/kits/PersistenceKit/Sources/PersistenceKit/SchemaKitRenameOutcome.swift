// SchemaKitRenameOutcome.swift

/// The result of `Storage.renameSchemaKit(from:to:)` (SPEC I-7a).
public enum SchemaKitRenameOutcome: Sendable, Equatable {
    /// A row under the old id moved to the new id; `version` is the version it carried.
    case renamed(version: Int)
    /// No row exists under the old id; nothing changed.
    case noRow
    /// Rows exist under both ids; nothing changed.
    case conflict(oldVersion: Int, newVersion: Int)
}
