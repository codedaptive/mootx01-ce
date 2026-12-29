use crate::OnnxRuntimeError;

pub(crate) fn ort_status(error: ort::Error) -> OnnxRuntimeError {
    OnnxRuntimeError::OrtStatus { message: error.message().to_string() }
}
