use model_runtime_kit::export_receipt::ModelPackageReceipt;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

pub(super) fn member_folder_names(directory: &Path) -> Result<Vec<String>, RuntimeFailure> {
    let receipt = ModelPackageReceipt::path_in(directory);
    let mut names = Vec::new();
    for entry in std::fs::read_dir(directory).map_err(|_| RuntimeFailure::AssetMismatch)? {
        let entry = entry.map_err(|_| RuntimeFailure::AssetMismatch)?;
        if entry.file_type().map_err(|_| RuntimeFailure::AssetMismatch)?.is_dir() || Some(entry.file_name().as_os_str()) == receipt.file_name() {
            continue;
        }
        names.push(entry.file_name().into_string().map_err(|_| RuntimeFailure::AssetMismatch)?);
    }
    names.sort();
    Ok(names)
}
