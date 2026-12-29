use std::path::Path;
use super::read_failure::ReadFailure;
use super::read_receipt::read_receipt;
use super::ModelPackageReceiptError;

pub fn read_bytes_if_present(path: &Path) -> Result<Option<Vec<u8>>, ModelPackageReceiptError> {
    match read_receipt(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(ReadFailure::Absent) => Ok(None),
        Err(ReadFailure::Refused(error)) => Err(error),
    }
}
