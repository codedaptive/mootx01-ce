/// Record the configured ONNX Runtime library path without loading anything.
/// `recall_compression.ort_library` names the process runtime for every ONNX model,
/// using the selected profile's value when available. A later call replaces the
/// recorded path, with no effect once a runtime is loaded. No `ort_library`, a
/// non-string value, or absent or unreadable settings configure nothing; any
/// string is recorded as given, so a relative, empty or missing path is refused
/// by the load as `LibraryNotFound` and `ORT_DYLIB_PATH` is not consulted.
/// `None` uses the product configuration directory.
pub fn configure_onnx_runtime_from_settings(config_dir: Option<&std::path::Path>) {
    let owned;
    let dir = match config_dir {
        Some(dir) => dir,
        None => { owned = moot_product_identity::storage::configuration_directory(); &owned }
    };
    let Ok(raw) = std::fs::read(dir.join("config.json")) else { return; };
    let Ok(root) = serde_json::from_slice::<serde_json::Value>(&raw) else { return; };
    let Some(block) = root.get("recall_compression") else { return; };
    if let Some(serde_json::Value::String(path)) = crate::recall_compression_builder::ort_library_setting(
        block, crate::process_model_runtime::physical_memory_bytes(), cfg!(target_os="ios"),
    ) {
        onnx_runtime_lib::configure_library_path(std::path::PathBuf::from(path));
    }
}
