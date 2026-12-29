use std::path::Path;

use model_runtime_kit::export_receipt::FILE_NAME as RECEIPT_FILE_NAME;
use model_runtime_kit::{raw_digest, streamed_sha256, ModelAsset, ModelPackageDescriptor, RuntimeFailure};

use super::OnnxTinyPackage;
use crate::nu_extract_receipt_fields::NuExtractReceiptFields;
use crate::NuExtractExportReceipt;

impl OnnxTinyPackage {
    pub fn descriptor(directory: &Path, model_version: &str) -> Result<ModelPackageDescriptor, RuntimeFailure> {
        let receipt_path = NuExtractExportReceipt::path_in(directory);
        let (receipt_bytes, receipt) = match NuExtractReceiptFields::read(&receipt_path)
            .map_err(|_| RuntimeFailure::UnsupportedPackage)? {
            Some((bytes, fields)) => (Some(bytes), fields),
            None => (None, NuExtractReceiptFields::default()),
        };
        let assets = Self::FILE_NAMES.iter().filter_map(|name| match *name {
            RECEIPT_FILE_NAME => receipt_bytes.as_deref().map(|bytes| receipt_asset(&receipt_path, bytes)),
            _ => Some(file_asset(name, &directory.join(name))),
        }).collect::<Result<Vec<_>, _>>()?;
        let installed = assets.iter().try_fold(0i64, |sum, asset| sum.checked_add(asset.bytes))
            .ok_or(RuntimeFailure::UnsupportedPackage)?;
        let peak = Self::charged_peak_bytes(receipt.measured_peak_bytes, installed);
        let tokenizer_hash = assets.iter().find(|asset| asset.name == "tokenizer.json")
            .map(|asset| asset.sha256.clone()).ok_or(RuntimeFailure::AssetMismatch)?;
        let mut descriptor = ModelPackageDescriptor {
            package_id: String::new(),
            checkpoint_revision: receipt.weights_id.unwrap_or_else(|| model_version.into()),
            assets,
            tokenizer_hash,
            architecture: Self::ARCHITECTURE.into(),
            precision: "onnx".into(),
            backend_abi: Self::BACKEND_ABI.into(),
            adapter_version: "tiny-fact-values-v16".into(),
            supported_task_kinds: ["structured-generation".into()].into(),
            languages: ["en".into()].into(),
            input_limit: 64 * 1024,
            output_limit: 1024,
            installed_bytes: installed,
            estimated_peak_bytes: peak,
        };
        descriptor.package_id = descriptor.derived_package_id()?;
        descriptor.validate_identity()?;
        Ok(descriptor)
    }
}

fn receipt_asset(path: &Path, bytes: &[u8]) -> Result<ModelAsset, RuntimeFailure> {
    let size = i64::try_from(bytes.len()).map_err(|_| RuntimeFailure::UnsupportedPackage)?;
    Ok(ModelAsset::new(RECEIPT_FILE_NAME, path.display().to_string(), raw_digest(bytes), size))
}

fn file_asset(name: &str, path: &Path) -> Result<ModelAsset, RuntimeFailure> {
    let metadata = std::fs::symlink_metadata(path).map_err(|_| RuntimeFailure::AssetMismatch)?;
    if !metadata.is_file() {
        return Err(RuntimeFailure::AssetMismatch);
    }
    let bytes = i64::try_from(metadata.len()).map_err(|_| RuntimeFailure::UnsupportedPackage)?;
    let sha256 = streamed_sha256(path, bytes).map_err(|_| RuntimeFailure::AssetMismatch)?;
    Ok(ModelAsset::new(name, path.display().to_string(), sha256, bytes))
}
