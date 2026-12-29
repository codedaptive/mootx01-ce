use std::ffi::{OsStr, OsString};
use super::FILE_NAME;

pub fn receipt_name_beside(asset_name: &OsStr) -> OsString {
    let mut name = asset_name.to_os_string();
    name.push(".");
    name.push(FILE_NAME);
    name
}
