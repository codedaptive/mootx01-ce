use super::receipt_asset::receipt_asset;
use crate::charge_logging::charge_logging;
use super::{BACKEND_ABI, INPUT_LIMIT};
use crate::fact_judge_package::{FactJudgePackage, JUDGE_MANIFEST_NAME};
use model_runtime_kit::export_receipt::{read_bytes, ModelPackageReceipt, ModelPackageReceiptError, FILE_NAME as RECEIPT_FILE_NAME};
use std::path::Path;
use model_runtime_kit::{ModelAsset, ModelPackageDescriptor, RuntimeFailure};

/// The judge package's runtime descriptor, its charge's log line (if any) on stderr.
pub fn descriptor(package: &FactJudgePackage) -> Result<ModelPackageDescriptor, RuntimeFailure> {
    // The crate has no logging facade, so the line goes to stderr, as the Tiny's.
    descriptor_logging(package, |line| eprintln!("{line}"))
}

/// The judge package's runtime descriptor: its assets, installed bytes and
/// admission charge, passing the charge's one log line to `log` when a model
/// judge's measured peak is below its installed bytes (see `crate::charge_logging`).
pub(super) fn descriptor_logging(package: &FactJudgePackage, log: impl FnMut(&str)) -> Result<ModelPackageDescriptor, RuntimeFailure> {
    let (receipt, receipt_bytes) = receipt(package)?;
    let mut assets = package.files_sha256.iter().filter(|(path, _)| *path != RECEIPT_FILE_NAME)
        .map(|(path, sha)| file_asset(package, path, sha)).collect::<Result<Vec<_>, _>>()?;
    assets.push(file_asset(package, JUDGE_MANIFEST_NAME, &package.identity)?);
    assets.extend(receipt);
    assets.sort_by(|a, b| a.name.cmp(&b.name));
    let installed = assets.iter().try_fold(0i64, |n, a| n.checked_add(a.bytes)).ok_or(RuntimeFailure::UnsupportedPackage)?;
    // Only a model judge (a runtime) uses its receipt's peak; a stub's receipt, if any, is listed
    // as an asset but its peak is not used, so it is charged installed with no line. The line names the package by its folder
    // (several packages share an architecture): the last path component only, never the full path.
    let measured = package.runtime.as_ref().and(receipt_bytes).and_then(|bytes| ModelPackageReceipt::from_slice(&bytes).ok())
        .map(|receipt| receipt.measured_peak_bytes);
    let folder = package.directory.components().next_back().map_or_else(String::new, |c| c.as_os_str().to_string_lossy().into_owned());
    let peak = charge_logging(measured, installed, &format!("judge {folder}"), log);
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(),
        checkpoint_revision: package.identity.clone(),
        tokenizer_hash: String::new(),
        assets,
        architecture: package.architecture.clone(),
        precision: package.runtime.clone().unwrap_or_else(|| "none".into()),
        backend_abi: BACKEND_ABI.into(),
        adapter_version: package.prompt_format.clone(),
        supported_task_kinds: ["classification".into()].into(),
        languages: ["en".into()].into(),
        input_limit: INPUT_LIMIT,
        output_limit: 0,
        installed_bytes: installed,
        estimated_peak_bytes: peak,
    };
    descriptor.package_id = descriptor.derived_package_id()?;
    descriptor.validate_identity()?;
    Ok(descriptor)
}

pub(super) fn model_asset(path: &Path, relative: &str, sha256: &str, bytes: impl TryInto<i64>) -> Result<ModelAsset, RuntimeFailure> {
    Ok(ModelAsset::new(format!("judge/{relative}"), path.display().to_string(), sha256,
        bytes.try_into().map_err(|_| RuntimeFailure::UnsupportedPackage)?))
}

fn file_asset(package: &FactJudgePackage, relative: &str, sha256: &str) -> Result<ModelAsset, RuntimeFailure> {
    let path = package.directory.join(relative);
    let metadata = std::fs::symlink_metadata(&path).map_err(|_| RuntimeFailure::AssetMismatch)?;
    if !metadata.is_file() {
        return Err(RuntimeFailure::UnsupportedPackage);
    }
    model_asset(&path, relative, sha256, metadata.len())
}

fn receipt(package: &FactJudgePackage) -> Result<(Option<ModelAsset>, Option<Vec<u8>>), RuntimeFailure> {
    let path = ModelPackageReceipt::path_in(&package.directory);
    let size = match std::fs::symlink_metadata(&path) {
        Ok(metadata) => Some(metadata.len()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok((None, None)),
        Err(_) => None,
    };
    let bytes = match read_bytes(&path) {
        Ok(bytes) => Some(bytes),
        Err(ModelPackageReceiptError::Unavailable(_)) => None,
        Err(ModelPackageReceiptError::Invalid(_) | ModelPackageReceiptError::Tampered(_)) =>
            return Err(RuntimeFailure::UnsupportedPackage),
    };
    let asset = receipt_asset(&path, package.files_sha256.get(RECEIPT_FILE_NAME).map(String::as_str), size, bytes.as_deref())?;
    Ok((asset, bytes))
}
