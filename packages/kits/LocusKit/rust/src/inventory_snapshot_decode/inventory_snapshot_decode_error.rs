use uuid::Uuid;

/// The snapshot contract is fail-closed: no malformed field is replaced with
/// a generated ID, empty string, or zero value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InventorySnapshotDecodeError {
    MissingColumn { table: &'static str, column: &'static str },
    InvalidValue { table: &'static str, column: &'static str, detail: String },
    DuplicateNode { id: Uuid },
    InvalidAncestry { drawer_id: String, detail: String },
}
