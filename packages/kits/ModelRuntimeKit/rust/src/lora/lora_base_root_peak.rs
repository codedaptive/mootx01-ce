use std::path::Path;
use crate::export_receipt::{read_bytes_if_present, ModelPackageReceipt, ModelPackageReceiptError};

pub fn lora_base_root_peak(directory: &Path) -> Result<Option<i64>, ModelPackageReceiptError> {
    match read_bytes_if_present(&ModelPackageReceipt::path_in(directory)) {
        Ok(Some(bytes)) => Ok(ModelPackageReceipt::from_slice(&bytes).ok().map(|receipt| receipt.measured_peak_bytes)),
        Ok(None) | Err(ModelPackageReceiptError::Unavailable(_) | ModelPackageReceiptError::Invalid(_)) => Ok(None),
        Err(error @ ModelPackageReceiptError::Tampered(_)) => Err(error),
    }
}
