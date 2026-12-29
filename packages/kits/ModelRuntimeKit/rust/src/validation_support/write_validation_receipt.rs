use std::env;
use std::path::{Path, PathBuf};
use serde_json::Value;
use super::{receipt_destination, write_validation_receipt_to};

pub fn write_validation_receipt(receipt: &Value, default_name: &str, package_dir: &Path) -> Result<PathBuf, String> {
    let destination = receipt_destination(env::var_os("MOOT_LORA_RECEIPT_PATH").as_deref(), &env::temp_dir(), default_name);
    write_validation_receipt_to(receipt, &destination, package_dir)
}
