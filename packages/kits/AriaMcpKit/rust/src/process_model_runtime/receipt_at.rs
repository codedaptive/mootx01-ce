use std::path::Path;
use model_runtime_kit::{ModelAsset,RuntimeFailure};
use model_runtime_kit::export_receipt::{FILE_NAME,ModelPackageReceipt};
use crate::sha256_hex::sha256_hex;
use super::present_receipt_bytes::present_receipt_bytes;

pub(super) fn receipt_at(path:&Path)->Result<(Option<ModelAsset>,Option<i64>),RuntimeFailure> {
    let Some(bytes)=present_receipt_bytes(path).map_err(|_|RuntimeFailure::UnsupportedPackage)? else {return Ok((None,None));};
    let count=i64::try_from(bytes.len()).map_err(|_|RuntimeFailure::UnsupportedPackage)?;
    let peak=ModelPackageReceipt::from_slice(&bytes).ok().map(|receipt|receipt.measured_peak_bytes);
    Ok((Some(ModelAsset::new(FILE_NAME,path.display().to_string(),sha256_hex(&bytes),count)),peak))
}
