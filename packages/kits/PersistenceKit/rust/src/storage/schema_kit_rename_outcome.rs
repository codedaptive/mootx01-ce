//! `SchemaKitRenameOutcome`: the result of `Storage::rename_schema_kit`.

/// The result of `Storage::rename_schema_kit` (SPEC I-7a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaKitRenameOutcome {
    /// A row under the old id moved to the new id; `version` is the version it carried.
    Renamed { version: i32 },
    /// No row exists under the old id; nothing changed.
    NoRow,
    /// Rows exist under both ids; nothing changed.
    Conflict { old_version: i32, new_version: i32 },
}
