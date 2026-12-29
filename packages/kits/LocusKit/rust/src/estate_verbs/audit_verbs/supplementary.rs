/// Accepted verbs for `append_supplementary_audit`. Currently exactly
/// one value: GLK's dataset-handle expunge path (`coordinator.rs`)
/// appends a `"datasetTableDrop"` side-channel event when a `.dataset`-kind
/// handle's cross-kit table-drop succeeds. A genuine new supplementary
/// verb is a deliberate addition to this list — never a caller-supplied
/// free string.
pub const SUPPLEMENTARY: [&str; 1] = ["datasetTableDrop"];
