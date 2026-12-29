use ort::ErrorCode;

use crate::ListRefusalClass;

pub(crate) fn list_refusal_class_from_code(code: ErrorCode) -> ListRefusalClass {
    match code {
        ErrorCode::NoSuchFile => ListRefusalClass::NoSuchFile,
        ErrorCode::InvalidProtobuf => ListRefusalClass::InvalidProtobuf,
        ErrorCode::InvalidGraph => ListRefusalClass::InvalidGraph,
        _ => ListRefusalClass::Other,
    }
}

#[cfg(test)]
#[path = "list_refusal_class_from_code_tests.rs"]
mod tests;
