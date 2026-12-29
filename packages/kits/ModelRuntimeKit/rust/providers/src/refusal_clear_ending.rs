use onnx_runtime_lib::OnnxRuntimeError;

pub fn refusal_clear_ending(cleared: &Result<usize, OnnxRuntimeError>) -> String {
    match cleared {
        Ok(removed) => format!("; the plan was discarded and {removed} cache entries removed"),
        Err(error) => format!("; the plan was discarded; its cache entries could not be removed: {error}"),
    }
}
