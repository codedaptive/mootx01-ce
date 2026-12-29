use std::path::Path;
use super::read_failure::ReadFailure;
use super::read_receipt::read_receipt;
use super::ModelPackageReceiptError;

pub fn read_bytes(path: &Path) -> Result<Vec<u8>, ModelPackageReceiptError> {
    read_receipt(path).map_err(|failure| match failure {
        ReadFailure::Absent => ModelPackageReceiptError::Unavailable("export receipt is missing beside the model".into()),
        ReadFailure::Refused(error) => error,
    })
}
