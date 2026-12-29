//! The measured-peak receipt a model package carries in its directory
//! (`export-receipt.json`) or a model asset carries beside itself
//! (`<asset file name>.export-receipt.json`), and the reading rules every
//! export receipt shares: at most `MAXIMUM_BYTES`, no symlink, `schema_version`
//! `SCHEMA_VERSION`, unknown keys ignored, a repeated key keeps its first value,
//! integers are JSON integers (MODELRUNTIMEKIT_SPEC § Receipts beside a model
//! asset). Swift twins: `ModelPackageReceipt`, `ModelReceiptFile`.

mod read_failure;
mod read_receipt;
mod read_bytes;
mod read_bytes_if_present;
mod receipt_name_beside;
mod model_package_receipt;
mod model_package_receipt_impl;
mod model_package_receipt_error;
mod display_for_model_package_receipt_error;
mod error_for_model_package_receipt_error;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod receipt_name_beside_tests;
#[cfg(test)]
mod read_bytes_if_present_tests;

pub use read_bytes::read_bytes;
pub use read_bytes_if_present::read_bytes_if_present;
pub use receipt_name_beside::receipt_name_beside;
pub use model_package_receipt::*;
pub use model_package_receipt_error::*;

/// The receipt's file name in a package directory, and the suffix of one
/// beside an asset.
pub const FILE_NAME: &str = "export-receipt.json";
/// The only receipt layout this product reads.
pub const SCHEMA_VERSION: u64 = 1;
/// A receipt is a few dozen bytes; anything past this is refused unread.
pub const MAXIMUM_BYTES: u64 = 64 * 1024;
