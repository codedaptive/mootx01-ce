use fact_extraction_kit_providers::FactJudgePackage;
use std::path::{Path, PathBuf};

/// The folder `ship_dir/package_name` and the package loaded from it, with
/// the template digest its `judge_manifest.json` declares. Panics when the
/// manifest is unreadable or invalid, or the load fails.
pub fn load_shipped_package(ship_dir: &Path, package_name: &str) -> (PathBuf, FactJudgePackage) {
    #[derive(serde::Deserialize)]
    struct Manifest { template_sha256: String }
    let dir = ship_dir.join(package_name);
    let manifest = std::fs::read(dir.join("judge_manifest.json")).expect("judge_manifest.json is unreadable");
    let digest = serde_json::from_slice::<Manifest>(&manifest).expect("judge_manifest.json is invalid").template_sha256;
    let package = FactJudgePackage::load(&dir, &digest).unwrap_or_else(|error| panic!("{package_name}: load: {error:?}"));
    (dir, package)
}
