use super::support::{invalid, sha256_file};
use super::receipt_hash::receipt_hash;
use super::JUDGE_MANIFEST_NAME;
use model_runtime_kit::export_receipt::FILE_NAME as RECEIPT_FILE_NAME;
use fact_extraction_kit::FactExtractionError;
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn verify_files(directory: &Path, expected: &BTreeMap<String, String>) -> Result<(), FactExtractionError> {
    fn walk(root: &Path, relative: &str, receipt_pinned: bool, found: &mut BTreeMap<String, String>) -> Result<(), FactExtractionError> {
        let entries = std::fs::read_dir(root.join(relative)).map_err(|_| invalid("judge package is unreadable"))?;
        for entry in entries {
            let entry = entry.map_err(|_| invalid("judge package is unreadable"))?;
            let name = entry.file_name().into_string().map_err(|_| invalid("judge package filename is not UTF-8"))?;
            let path = if relative.is_empty() { name } else { format!("{relative}/{name}") };
            if path == RECEIPT_FILE_NAME {
                if let Some(hash) = receipt_hash(&entry.path(), entry.path().symlink_metadata(), receipt_pinned) {
                    found.insert(path, hash);
                }
                continue;
            }
            let kind = entry.path().symlink_metadata().map_err(|_| invalid("judge package is unreadable"))?.file_type();
            if kind.is_dir() {
                walk(root, &path, receipt_pinned, found)?;
            } else if kind.is_file() {
                if path == JUDGE_MANIFEST_NAME || path == model_runtime_kit::INSTALLED_PACKAGE_FILE {
                    continue;
                }
                found.insert(path.clone(), sha256_file(&root.join(&path))?);
            } else {
                return Err(invalid("judge package holds a non-regular entry"));
            }
        }
        Ok(())
    }
    let mut found = BTreeMap::new();
    walk(directory, "", expected.contains_key(RECEIPT_FILE_NAME), &mut found)?;
    let mut expected = expected.clone();
    if !found.contains_key(RECEIPT_FILE_NAME) {
        expected.remove(RECEIPT_FILE_NAME);
    }
    if !found.keys().eq(expected.keys()) {
        return Err(invalid("judge package file set differs"));
    }
    if found != expected {
        return Err(invalid("judge package file hash differs"));
    }
    Ok(())
}
