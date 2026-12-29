use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use serde_json::Value;
use uuid::Uuid;

pub fn write_validation_receipt_to(
    receipt: &Value, path: &Path, package_dir: &Path,
) -> Result<PathBuf, String> {
    let name = path.file_name().ok_or("invalid receipt path")?;
    let parent = path.parent().filter(|dir| !dir.as_os_str().is_empty()).unwrap_or(Path::new("."))
        .canonicalize().map_err(|error| error.to_string())?;
    if parent.starts_with(package_dir.canonicalize().map_err(|error| error.to_string())?) {
        return Err("the receipt must stay outside the package".into());
    }
    let mut sorted = receipt.clone();
    sorted.sort_all_objects();
    let temporary = parent.join(format!(".{}.tmp", Uuid::new_v4()));
    let mut file = fs::File::create_new(&temporary).map_err(|error| error.to_string())?;
    let result = file.write_all(sorted.to_string().as_bytes());
    drop(file);
    if let Err(error) = result.and_then(|_| fs::rename(&temporary, parent.join(name))) {
        let _ = fs::remove_file(temporary);
        return Err(error.to_string());
    }
    Ok(path.to_path_buf())
}
