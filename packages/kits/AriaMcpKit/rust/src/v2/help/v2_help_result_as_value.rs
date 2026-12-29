use serde_json::{json, Value};
use crate::v2::operation::{V2DirectoryRecord, V2OperationDescriptor};
use super::global_modifiers_help_text::GLOBAL_MODIFIERS_HELP_TEXT;
use super::v2_help_result::V2HelpResult;

impl V2HelpResult {
    pub fn as_value(&self) -> Value {
        match self {
            // Global modifiers are documented once here at the directory level,
            // absent from every per-tool input schema and per-operation help.
            // Pinned by Tests/Conformance/global_modifiers_help_fixture.json.
            Self::Directory { operations, directory_records } => json!({
                "operations": operations.iter().map(operation_value).collect::<Vec<_>>(),
                "directory_records": directory_records.iter().map(directory_value).collect::<Vec<_>>(),
                "global_modifiers": GLOBAL_MODIFIERS_HELP_TEXT,
            }),
            Self::Operation(operation) => json!({"operation":operation_value(operation)}),
            Self::Intent { intent, operations } => json!({"intent":intent,"operations":operations.iter().map(operation_value).collect::<Vec<_>>() }),
        }
    }
}

fn operation_value(operation: &V2OperationDescriptor) -> Value {
    json!({"id":operation.identity,"name":operation.public_name,"description":operation.help.description,"effect":operation.effect,"input_schema":operation.input_schema,"output_schema":operation.projection.output_schema,"intents":operation.help.intents})
}
fn directory_value(record: &V2DirectoryRecord) -> Value {
    json!({"recipe_id":record.recipe_id,"description":record.help.description,"callable":false,"callable_tools":record.callable_tools})
}
