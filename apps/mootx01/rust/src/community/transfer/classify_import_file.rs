//! `classify_import_file`: an import plan's read-only pass over a seed file.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use uuid::Uuid;

use super::classification_result::ClassificationResult;
use super::classify_import_bytes::classify_import_bytes;

/// Reads the file at `path` and classifies its records with
/// `classify_import_bytes` (Swift `classifyImportFile`). A read error is
/// `Err`.
pub fn classify_import_file(
    path: &Path,
    occupied: &HashSet<Uuid>,
    now_ms: i64,
) -> io::Result<ClassificationResult> {
    Ok(classify_import_bytes(&fs::read(path)?, occupied, now_ms))
}
