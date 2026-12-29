//! Records the ONNX Runtime library path before `mootai serve` builds its host
//! or answers a frame.

/// Calls `configure(None)`, then `serve()`, and returns what `serve` returns.
///
/// The child's ONNX models (FactExtractionKit's Rust judge, for one) load the
/// runtime through `onnx_runtime_lib::initialize(None)`, which loads the
/// recorded path, else `ORT_DYLIB_PATH`. `None` is the product configuration directory: the same one
/// the host reads this child's settings from in
/// `aria_mcp::runtime::configure_mootai_child_from_settings`. The host also
/// records the path per estate in `EstateHost::launch`, from the estate's
/// settings directory: a transient estate's own directory, which this process
/// does not see; a registered estate's is the product configuration directory,
/// the one read here.
/// The order mirrors AriaMcpKit's `open_default_estate`.
pub(crate) fn record_onnx_runtime_then_serve<R>(
    configure: impl FnOnce(Option<&std::path::Path>),
    serve: impl FnOnce() -> R,
) -> R {
    configure(None);
    serve()
}

#[cfg(test)]
#[path = "record_onnx_runtime_then_serve_tests.rs"]
mod tests;
