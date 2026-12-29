//! `ort_library_setting`: the ONNX Runtime library a recall-compression block
//! selects.
use super::select_config::select_config;

/// Resolve the process runtime setting using the same profile selection as the
/// scorer: the selected profile's `ort_library` when it sets one, else the
/// block's. When no ONNX profile is selected (model `mootdd`) or the selection
/// fails (an invalid `model`, an automatic choice whose profile is not
/// installed, or a selected profile without its own ONNX model and tokenizer),
/// the block's own `ort_library` is returned.
pub(crate) fn ort_library_setting(
    block: &serde_json::Value, memory: Option<u64>, is_ios: bool,
) -> Option<serde_json::Value> {
    match select_config(block, memory, is_ios) {
        Ok(Some(merged)) => merged.get("ort_library").cloned(),
        Ok(None) | Err(_) => block.get("ort_library").cloned(),
    }
}
