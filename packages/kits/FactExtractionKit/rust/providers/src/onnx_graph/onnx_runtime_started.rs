use model_runtime_kit::WalkFailure;

pub(crate) fn onnx_runtime_started<T, E: std::fmt::Display, F>(started: Result<T, E>) -> Result<(), WalkFailure<F>> {
    started.map(|_| ()).map_err(|e| WalkFailure::NoRung(e.to_string()))
}

#[cfg(test)]
#[path = "onnx_runtime_started_tests.rs"]
mod tests;
