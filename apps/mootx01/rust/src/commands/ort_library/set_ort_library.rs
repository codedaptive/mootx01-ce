use std::path::Path;

use serde_json::Value;

use super::{repointed_ort_values, OrtLibraryOutcome};
use crate::commands::names_recall_key;
use crate::core::home_dir::home_dir;
use crate::core::local_app_data::local_app_data;

pub fn set_ort_library(settings_dir: &Path, library: &Path) -> Result<OrtLibraryOutcome, String> {
    let earlier_lib = cfg!(windows).then(|| local_app_data(&home_dir()).join("Programs").join("lib"));
    set_ort_library_replacing(settings_dir, library, earlier_lib.as_deref())
}

fn set_ort_library_replacing(settings_dir: &Path, library: &Path, replace_under: Option<&Path>)
    -> Result<OrtLibraryOutcome, String> {
    match std::fs::metadata(library) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(format!("{} is not a regular file", library.display())),
        Err(error) => return Err(format!("{} is missing or unreadable: {error}", library.display())),
    }
    let root: Option<Value> = std::fs::read(settings_dir.join("config.json")).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let library_text = library.display().to_string();
    let repointed = root.as_ref().zip(replace_under).map(|(root, dir)| repointed_ort_values(root, dir)).unwrap_or_default();
    if !repointed.is_empty() {
        let paths: Vec<Vec<&str>> = repointed.iter().map(|path| path.iter().map(String::as_str).collect()).collect();
        let pairs: Vec<(&[&str], &str)> = paths.iter().map(|path| (path.as_slice(), library_text.as_str())).collect();
        moot_product_identity::settings::write_nested_values(settings_dir, &pairs)?;
        return Ok(OrtLibraryOutcome::Written);
    }
    if root.as_ref().is_some_and(|root| names_recall_key(root, "ort_library")) { return Ok(OrtLibraryOutcome::Kept); }
    moot_product_identity::settings::write_values(settings_dir, "recall_compression", &[("ort_library".into(), library_text)])?;
    Ok(OrtLibraryOutcome::Written)
}

#[cfg(test)]
#[path = "set_ort_library_tests.rs"]
mod tests;
