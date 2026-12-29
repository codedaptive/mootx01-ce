// codechi:test rit
use model_runtime_kit::ModelCompiledEntry;
use model_runtime_kit_providers::coreml_entry;
use std::path::Path;

const ONNX: &str = "/models/llmlingua/model.onnx";

fn regular_file(cache: &Path) {
    std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
    std::fs::write(cache, "").unwrap();
}

#[cfg(unix)]
#[test]
fn coreml_entry_reads_unreadable_when_the_cache_is_a_regular_file_on_unix() {
    let root = std::env::temp_dir().join(format!("coreml-entry-{}", uuid::Uuid::new_v4()));
    regular_file(&root.join("cache"));
    assert_eq!(coreml_entry(&root.join("cache"), Path::new(ONNX)), ModelCompiledEntry::Unreadable);
    std::fs::remove_dir_all(&root).ok();
}
