use std::path::Path;
use model_runtime_kit::protocol::runtime_failure_name;
use fact_extraction_kit_providers::{NuExtractExportReceipt,NuExtractReceiptFields,OnnxTinyPackage};
use super::{require_fits_budget,verify_installed_record,DEFAULT_MODEL_VERSION};
use super::present_receipt_bytes::present_receipt_bytes;
#[cfg(feature="arctic-selector")]
use super::{fact_finders_runtime,judge_descriptor};

pub fn validate_installed_package(kind:&str,directory:&Path,selector:Option<&Path>)->Result<Option<String>,String> {
    if model_runtime_kit::InstalledModelPackage::read(directory)?.is_none() {
        return Err("installed model package has no install record".into());
    }
    verify_installed_record(directory)?;
    match kind {
        #[cfg(feature="arctic-selector")]
        "finder" => {
            fact_finders_runtime::validate_package(directory)?;
            Ok(None)
        }
        #[cfg(feature="arctic-selector")]
        "judge" => {
            let (descriptor,_)=judge_descriptor(directory,selector)?;
            require_fits_budget(&descriptor)
                .map_err(|failure|format!("the judge package is refused ({})",runtime_failure_name(&failure)))?;
            Ok(None)
        }
        "base" => model_runtime_kit::read_lora_base_manifest(directory)
            .map(|manifest| Some(manifest.checkpoint_sha256))
            .map_err(|refusal| format!("the base package is refused: {refusal}")),
        "adapter" => validate_adapter(directory).map(Some),
        "extractor" => {
            let weights_id=match present_receipt_bytes(&NuExtractExportReceipt::path_in(directory)) {
                Ok(Some(bytes)) => NuExtractReceiptFields::from_slice(&bytes).weights_id,
                Ok(None) => None,
                Err(refusal) => return Err(format!("the export receipt is refused: {refusal}")),
            };
            OnnxTinyPackage::descriptor(directory,DEFAULT_MODEL_VERSION)
                .and_then(|descriptor|require_fits_budget(&descriptor))
                .map_err(|failure|format!("the extractor package is refused ({})",runtime_failure_name(&failure)))?;
            Ok(weights_id)
        }
        "lattice-classifier" => {
            if !directory.join("model.onnx").is_file() {
                return Err("the lattice-classifier package has no model.onnx".into());
            }
            Ok(None)
        }
        other => {
            let _=selector;
            Err(format!("unsupported model package kind {other}"))
        }
    }
}

fn validate_adapter(directory: &Path) -> Result<String, String> {
    use model_runtime_kit::{lora_check_tensor_file, LoraAdapterManifest, LoraTensorFile};

    let package = directory.file_name().unwrap_or(directory.as_os_str()).to_string_lossy();
    let read = |name: &str| {
        std::fs::read(directory.join(name)).map_err(|error| {
            format!("the adapter package is refused: {name} is unreadable: {error}")
        })
    };
    let refused = |refusal| format!("the adapter package is refused: {refusal}");
    let manifest = LoraAdapterManifest::from_slice(&package, &read("adapter-manifest.json")?)
        .map_err(refused)?;
    let tensor_bytes = read("adapter.safetensors")?;
    let file = LoraTensorFile::from_slice(&manifest.adapter_id, &tensor_bytes).map_err(refused)?;
    lora_check_tensor_file(&manifest, &file).map_err(refused)?;
    Ok(crate::sha256_hex::sha256_hex(&tensor_bytes))
}
