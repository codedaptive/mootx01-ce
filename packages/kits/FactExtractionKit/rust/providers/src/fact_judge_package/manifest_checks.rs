use super::manifest::Manifest;
use super::support::invalid;
use super::{CROSS_ENCODER_ARCHITECTURE, CROSS_ENCODER_V2_ARCHITECTURE, JUDGE_RUNTIME_ONNX};
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::export_receipt::FILE_NAME as RECEIPT_FILE_NAME;
use std::collections::{BTreeMap, BTreeSet};

const MODEL_ROLES: [&str; 2] = ["model", "tokenizer"];

pub(super) fn own_prompt_format(architecture: &str, runtime: Option<&str>) -> Option<&'static str> {
    match (architecture, runtime) {
        (CROSS_ENCODER_ARCHITECTURE | CROSS_ENCODER_V2_ARCHITECTURE, Some(JUDGE_RUNTIME_ONNX)) => {
            Some(crate::cross_encoder_judge_text::CROSS_ENCODER_PROMPT_FORMAT_V2)
        }
        _ => None,
    }
}

pub(super) fn check_max_tokens(max_tokens: Option<i64>) -> Result<usize, FactExtractionError> {
    match max_tokens {
        None => Err(invalid("judge package names no max_tokens")),
        Some(n) if n < 1 || n > crate::bonsai_judge_text::BONSAI_TEXT_TOKEN_CAP as i64 => {
            Err(invalid("judge max_tokens is outside 1...2047"))
        }
        Some(n) => Ok(n as usize),
    }
}

/// A package-relative path: `/`-separated, with no empty, `.` or `..`
/// component (so no leading `/`), and no backslash.
fn is_package_path(path: &str) -> bool {
    !path.contains('\\') && path.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

pub(super) fn check_roles(manifest: &Manifest) -> Result<BTreeMap<String, String>, FactExtractionError> {
    let files = manifest.files.as_ref().ok_or_else(|| invalid("judge package names no files"))?;
    let roles: BTreeSet<&str> = files.keys().map(String::as_str).collect();
    let wanted: BTreeSet<&str> = MODEL_ROLES.into_iter().collect();
    if roles != wanted {
        return Err(invalid("judge files name the wrong roles"));
    }
    for path in files.values() {
        if !is_package_path(path) {
            return Err(invalid("judge files name an invalid path"));
        }
        if path.eq_ignore_ascii_case(RECEIPT_FILE_NAME) {
            return Err(invalid("judge package role names the export receipt"));
        }
        if !manifest.files_sha256.contains_key(path) {
            return Err(invalid("judge files name a file files_sha256 does not pin"));
        }
    }
    Ok(files.clone())
}
