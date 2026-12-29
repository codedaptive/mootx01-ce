use crate::InstalledModelPackage;
use super::installed_file_bytes::installed_file_bytes;

pub fn lora_base_charge(measured_peak_bytes: Option<i64>, installed: Option<&InstalledModelPackage>) -> i64 {
    measured_peak_bytes.unwrap_or(0).max(installed.map_or(0, installed_file_bytes))
}
