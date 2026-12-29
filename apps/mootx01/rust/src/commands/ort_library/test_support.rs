use super::super::set_ort_library_replacing;
use crate::commands::ort_library::OrtLibraryOutcome;
use crate::test_support::ScratchDir;
use std::path::Path;

pub(super) fn run(initial: Option<&str>, replace_under: Option<&str>, expected: OrtLibraryOutcome, name: &str) -> (serde_json::Value, String) {
    let root = ScratchDir::new("ort-set-replacing");
    let settings = root.join("settings");
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::create_dir_all(root.join("lib")).unwrap();
    let library = root.join("lib").join("onnxruntime.dll");
    std::fs::write(&library, b"runtime").unwrap();
    let library_text = library.display().to_string();
    let config = settings.join("config.json");
    if let Some(text) = initial {
        std::fs::write(&config, text.replace("NEW", &serde_json::Value::from(library_text.as_str()).to_string())).unwrap();
    }
    assert_eq!(set_ort_library_replacing(&settings, &library, replace_under.map(Path::new)), Ok(expected), "{name}");
    (serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap(), library_text)
}
