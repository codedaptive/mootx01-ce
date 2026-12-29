//! The installed lattice classifier package's descriptor, for FDC scoring. No KGFact selector activation.
#[cfg(feature="native-classifier")]
use std::path::Path;
#[cfg(feature="native-classifier")]
use model_runtime_kit::{ModelAsset,ModelPackageDescriptor,RuntimeFailure};

#[cfg(feature="native-classifier")]
pub(crate) fn classifier_descriptor(directory: &Path) -> Result<ModelPackageDescriptor, RuntimeFailure> {
    let data = std::fs::read(directory.join("config.json")).map_err(|_| RuntimeFailure::AssetMismatch)?;
    let root: serde_json::Value = serde_json::from_slice(&data).map_err(|_| RuntimeFailure::AssetMismatch)?;
    let fact = root.get("fact_extraction").ok_or(RuntimeFailure::AssetMismatch)?;
    let text = |key: &str| fact.get(key).and_then(|v| v.as_str()).ok_or(RuntimeFailure::AssetMismatch);
    let model = Path::new(text("classifier_onnx_asset")?);
    let version = text("classifier_version")?;
    if !model.is_absolute() || ends_in_dot_segment(model) || version.is_empty() {
        return Err(RuntimeFailure::AssetMismatch);
    }
    let mut assets = folder_assets(model)?;
    let tokenizer_hash = assets.iter().find(|a| a.name == "tokenizer.json").map(|a| a.sha256.clone())
        .ok_or(RuntimeFailure::AssetMismatch)?;
    let (installed, peak) = crate::process_model_runtime::measured_charge(&mut assets, model)?;
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: version.into(), tokenizer_hash, assets,
        architecture: lattice_lib_providers::ONNX_LATTICE_CLASSIFIER_ARCHITECTURE.into(), precision: "fp16".into(),
        backend_abi: "onnx-gliclass-v1".into(), adapter_version: "1".into(),
        supported_task_kinds: ["classification".into()].into(),
        languages: fact.get("classifier_languages").and_then(|v|v.as_array()).map(|values|values.iter().filter_map(|v|v.as_str().map(str::to_owned)).collect()).unwrap_or_else(||["en".into()].into()), input_limit: 64 * 1024, output_limit: 0,
        installed_bytes: installed, estimated_peak_bytes: peak,
    };
    descriptor.package_id = descriptor.derived_package_id()?;
    descriptor.validate_identity()?;
    Ok(descriptor)
}

#[cfg(feature="native-classifier")]
fn ends_in_dot_segment(model: &Path) -> bool {
    let separator = |b: &u8| std::path::is_separator(*b as char);
    let bytes = model.as_os_str().as_encoded_bytes();
    let end = bytes.iter().rposition(|b| !separator(b)).map_or(0, |i| i + 1);
    bytes[..end].rsplit(separator).next() == Some(b".".as_slice())
}

#[cfg(feature="native-classifier")]
fn folder_assets(model: &Path) -> Result<Vec<ModelAsset>, RuntimeFailure> {
    let mut receipt = model.file_name().ok_or(RuntimeFailure::AssetMismatch)?.to_os_string();
    receipt.push(format!(".{}", model_runtime_kit::export_receipt::FILE_NAME));
    let folder = model.parent().ok_or(RuntimeFailure::AssetMismatch)?;
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(|_| RuntimeFailure::AssetMismatch)? {
        let entry = entry.map_err(|_| RuntimeFailure::AssetMismatch)?;
        if !entry.file_type().map_err(|_| RuntimeFailure::AssetMismatch)?.is_file() || entry.file_name() == receipt {
            continue;
        }
        names.push(entry.file_name().into_string().map_err(|_| RuntimeFailure::AssetMismatch)?);
    }
    names.sort();
    if !names.iter().any(|name| Some(std::ffi::OsStr::new(name)) == model.file_name()) { return Err(RuntimeFailure::AssetMismatch); }
    names.iter().map(|name| crate::process_model_runtime::file(name, &folder.join(name))).collect()
}

#[cfg(all(test, feature="native-classifier"))]
mod classifier_package_tests;
