use super::{MemberFiles, FINDERS_RECIPE};
use model_runtime_kit::export_receipt::ModelPackageReceipt;
use model_runtime_kit::{ModelPackageDescriptor, RuntimeFailure};
use std::path::Path;

pub(super) fn descriptor(directory: &Path, files: &MemberFiles) -> Result<ModelPackageDescriptor, RuntimeFailure> {
    let mut assets = Vec::new();
    for name in &files.names {
        assets.push(super::super::file(name, &directory.join(name))?);
    }
    let (installed, peak, short) = super::super::receipt_charge(&mut assets, Some(&ModelPackageReceipt::path_in(directory)))?;
    assets.sort_by(|a, b| a.name.cmp(&b.name));
    let asset_sha = |name: &str| assets.iter().find(|a| a.name == name).map(|a| a.sha256.clone());
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(),
        checkpoint_revision: asset_sha(files.checkpoint).ok_or(RuntimeFailure::AssetMismatch)?,
        tokenizer_hash: match files.tokenizer {
            Some(name) => asset_sha(name).ok_or(RuntimeFailure::AssetMismatch)?,
            None => String::new(),
        },
        assets,
        architecture: files.architecture.into(),
        precision: files.precision.into(),
        backend_abi: files.backend_abi.into(),
        adapter_version: FINDERS_RECIPE.into(),
        supported_task_kinds: ["classification".into()].into(),
        languages: ["en".into()].into(),
        input_limit: 64 * 1024,
        output_limit: 0,
        installed_bytes: installed,
        estimated_peak_bytes: peak,
    };
    descriptor.package_id = descriptor.derived_package_id()?;
    descriptor.validate_identity()?;
    if let Some(measured) = short {
        let member = directory.file_name().unwrap_or_default().to_string_lossy();
        eprintln!("{}", super::super::short_peak_line(&member, measured, installed));
    }
    Ok(descriptor)
}
