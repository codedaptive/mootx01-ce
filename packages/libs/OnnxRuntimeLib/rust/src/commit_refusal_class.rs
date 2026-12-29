use ort::ErrorCode;

use crate::list_refusal_class_from_code::list_refusal_class_from_code;
use crate::ListRefusalClass;

pub(crate) fn commit_refusal_class(error: &ort::Error) -> ListRefusalClass {
    if error.code() == ErrorCode::GenericFailure && error.message().contains("ModelProto does not have a graph") {
        return ListRefusalClass::InvalidGraph;
    }
    list_refusal_class_from_code(error.code())
}

#[cfg(test)]
#[path = "commit_refusal_class_tests.rs"]
mod tests;
