use fact_extraction_kit_providers::fact_judge_runtime::descriptor;
use fact_extraction_kit_providers::FactJudgePackage;
use std::path::Path;

pub fn activation_check(package_name: &str, dir: &Path, package: &FactJudgePackage) {
    #[derive(serde::Deserialize)]
    struct Receipt { measured_peak_bytes: i64 }
    let descriptor = descriptor(package)
        .unwrap_or_else(|error| panic!("{package_name}: activation descriptor failed: RuntimeFailure::{error:?}"));
    let measured = std::fs::read(dir.join("export-receipt.json")).ok()
        .and_then(|bytes| serde_json::from_slice::<Receipt>(&bytes).ok()).map(|receipt| receipt.measured_peak_bytes);
    let (peak, installed) = (descriptor.estimated_peak_bytes, descriptor.installed_bytes);
    let expected = measured.map_or(installed, |measured| measured.max(installed));
    assert_eq!(peak, expected, "{package_name}: activation estimated_peak_bytes {peak} is not max(receipt {measured:?}, installed_bytes {installed})");
    println!("{package_name}: activation estimated_peak_bytes {peak} receipt measured_peak_bytes {measured:?} installed_bytes {installed}");
}
