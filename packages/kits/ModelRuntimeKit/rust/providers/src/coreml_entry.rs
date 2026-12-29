use model_runtime_kit::ModelCompiledEntry;
use onnx_runtime_lib::{cached_entry_has_partition, cached_graph_entries};
use std::path::Path;

pub fn coreml_entry(cache: &Path, onnx: &Path) -> ModelCompiledEntry {
    let Ok(entries) = cached_graph_entries(cache, onnx) else {
        return ModelCompiledEntry::Unreadable;
    };
    let mut unreadable = false;
    for entry in &entries {
        match cached_entry_has_partition(entry) {
            Ok(true) => return ModelCompiledEntry::InPlace,
            Ok(false) => {}
            Err(_) => unreadable = true,
        }
    }
    if unreadable { ModelCompiledEntry::Unreadable } else { ModelCompiledEntry::Missing }
}
