use std::path::Path;
use model_runtime_kit::export_receipt::{ModelPackageReceiptError,read_bytes};

pub(super) fn present_receipt_bytes(path:&Path)->Result<Option<Vec<u8>>,String> {
    match read_bytes(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(ModelPackageReceiptError::Unavailable(_)) => Ok(None),
        Err(ModelPackageReceiptError::Invalid(refusal)) => Err(refusal),
        Err(ModelPackageReceiptError::Tampered(refusal)) => Err(format!("NuExtract receipt tampered: {refusal}")),
    }
}
