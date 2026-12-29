//! `selector_descriptor`: the standalone selector package's descriptor.
use model_runtime_kit::{ModelPackageDescriptor, RuntimeFailure};
use std::path::Path;

pub(super) fn selector_descriptor(directory: &Path, digest: &str) -> Result<ModelPackageDescriptor, RuntimeFailure> {
    let graph = directory.join("model.onnx");
    let model = super::super::file("model.onnx", &graph)?;
    let checkpoint_revision = model.sha256.clone();
    let mut assets = vec![model];
    for name in fact_extraction_kit_providers::onnx_arctic_selector_files(directory, digest)
        .map_err(|_| RuntimeFailure::AssetMismatch)?
    {
        if name != "model.onnx" && name != "model.onnx.export-receipt.json" {
            assets.push(super::super::file(&name, &directory.join(&name))?);
        }
    }
    let (installed, peak) = super::super::measured_charge(&mut assets, &graph)?;
    assets.sort_by(|a, b| a.name.cmp(&b.name));
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(),
        checkpoint_revision,
        assets,
        tokenizer_hash: String::new(),
        architecture: "arctic-cls-multihead-v1".into(),
        precision: "fp16".into(),
        backend_abi: "onnx-arctic-selector-v1".into(),
        adapter_version: format!("arctic-selected-tiny-v2:{digest}"),
        supported_task_kinds: ["classification".into()].into(),
        languages: ["en".into()].into(),
        input_limit: 64 * 1024,
        output_limit: 0,
        installed_bytes: installed,
        estimated_peak_bytes: peak,
    };
    descriptor.package_id = descriptor.derived_package_id()?;
    descriptor.validate_identity()?;
    Ok(descriptor)
}
