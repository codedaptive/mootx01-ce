use super::support::sha256_file;
use model_runtime_kit::export_receipt::MAXIMUM_BYTES;
use std::path::Path;

pub(super) fn receipt_hash(entry: &Path, metadata: std::io::Result<std::fs::Metadata>, pinned: bool) -> Option<String> {
    metadata
        .ok()
        .filter(|metadata| pinned && metadata.is_file() && metadata.len() <= MAXIMUM_BYTES)
        .and_then(|_| sha256_file(entry).ok())
}
