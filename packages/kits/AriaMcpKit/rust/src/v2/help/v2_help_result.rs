use crate::v2::operation::{V2DirectoryRecord, V2OperationDescriptor};

#[derive(Debug, Clone, PartialEq)]
pub enum V2HelpResult {
    Directory { operations: Vec<V2OperationDescriptor>, directory_records: Vec<V2DirectoryRecord> },
    Operation(V2OperationDescriptor),
    Intent { intent: String, operations: Vec<V2OperationDescriptor> },
}
