use std::path::Path;

use crate::OnnxRuntimeError;

pub fn cached_entry_has_partition(entry: &Path) -> Result<bool, OnnxRuntimeError> {
    let not_read = |path: &Path, error: std::io::Error| OnnxRuntimeError::PlanFolderNotRead {
        path: path.to_path_buf(),
        message: error.to_string(),
    };
    let mut failed = None;
    for partition in std::fs::read_dir(entry).map_err(|e| not_read(entry, e))? {
        let partition = match partition {
            Ok(partition) => partition,
            Err(error) => {
                failed.get_or_insert_with(|| not_read(entry, error));
                continue;
            }
        };
        if !is_plan(&partition.file_name().to_string_lossy()) {
            continue;
        }
        let model = partition.path().join("model");
        match std::fs::metadata(&model) {
            Ok(_) => return Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                failed.get_or_insert_with(|| not_read(&model, error));
            }
        }
    }
    failed.map_or(Ok(false), Err)
}

fn is_plan(name: &str) -> bool {
    name.strip_suffix("_static_mlprogram")
        .is_some_and(|index| !index.is_empty() && index.bytes().all(|byte| byte.is_ascii_digit()))
}

#[cfg(test)]
#[path = "cached_entry_has_partition_tests.rs"]
mod tests;
