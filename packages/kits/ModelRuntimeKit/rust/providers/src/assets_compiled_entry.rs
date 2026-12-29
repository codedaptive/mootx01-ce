use model_runtime_kit::ModelCompiledEntry;

pub fn assets_compiled_entry(entries: &[ModelCompiledEntry]) -> ModelCompiledEntry {
    if entries.contains(&ModelCompiledEntry::Unreadable) {
        ModelCompiledEntry::Unreadable
    } else if entries.iter().all(|entry| *entry == ModelCompiledEntry::None) {
        ModelCompiledEntry::None
    } else if entries.iter().all(|entry| *entry == ModelCompiledEntry::InPlace) {
        ModelCompiledEntry::InPlace
    } else {
        ModelCompiledEntry::Missing
    }
}
