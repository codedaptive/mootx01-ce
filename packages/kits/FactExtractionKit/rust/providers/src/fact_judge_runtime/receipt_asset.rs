use super::descriptor::model_asset;
use model_runtime_kit::export_receipt::FILE_NAME as RECEIPT_FILE_NAME;
use model_runtime_kit::{ModelAsset, RuntimeFailure};
use sha2::Digest as _;
use std::path::Path;

/// The receipt's package asset: only tampering refuses. Pinned bytes whose sha256
/// differs from `pin` are `AssetMismatch`; any other pinned receipt, readable or
/// not, is listed under its pin; an unpinned receipt is listed hashed from the
/// bytes read, and an unpinned one that could not be read is no asset.
pub(super) fn receipt_asset(path: &Path, pin: Option<&str>, size: Option<u64>, bytes: Option<&[u8]>) -> Result<Option<ModelAsset>, RuntimeFailure> {
    let digest = |bytes: &[u8]| format!("{:x}", sha2::Sha256::digest(bytes));
    match (pin, bytes) {
        (Some(pin), Some(bytes)) if digest(bytes) != pin => Err(RuntimeFailure::AssetMismatch),
        // A pinned receipt whose lstat failed is listed at 0 bytes, since its size is unknown; it is charged installed when its bytes cannot be read.
        (Some(pin), _) => model_asset(path, RECEIPT_FILE_NAME, pin, size.unwrap_or(0)).map(Some),
        (None, Some(bytes)) => model_asset(path, RECEIPT_FILE_NAME, &digest(bytes), bytes.len()).map(Some),
        (None, None) => Ok(None),
    }
}
