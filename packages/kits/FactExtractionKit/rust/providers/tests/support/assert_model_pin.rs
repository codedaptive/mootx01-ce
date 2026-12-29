use std::path::Path;

pub fn assert_model_pin(folder: &Path, pin: &str) {
    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("judge_manifest.json")).unwrap()).unwrap();
    let model = manifest["files"]["model"].as_str().unwrap();
    assert_eq!(manifest["asset_sha256"], pin);
    assert_eq!(manifest["files_sha256"][model], pin);
}
