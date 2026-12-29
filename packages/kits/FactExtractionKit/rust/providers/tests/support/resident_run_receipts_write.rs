use crate::resident_run_receipts::ResidentRunReceipts;
use model_runtime_kit::validation_support::{receipt_destination, write_validation_receipt_to, PeakMethod};
use model_runtime_kit::{LoraBaseManifest, ResidentBaseLoadRecord};
use std::ffi::OsStr;
use std::path::Path;

impl ResidentRunReceipts {
    pub fn write(
        record: &ResidentBaseLoadRecord, manifest: &LoraBaseManifest, adapter_id: &str, port: &str,
        peak_bytes: i64, peak_method: PeakMethod, receipt_path: Option<&OsStr>, temp_dir: &Path, package_dir: &Path,
    ) -> Result<Self, String> {
        let destination = receipt_destination(receipt_path, temp_dir, &format!("moot-resident-generation-{port}.json"));
        let previous = match std::fs::read(&destination) {
            Ok(bytes) => Some(serde_json::from_slice(&bytes).map_err(|error| error.to_string())?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.to_string()),
        };
        let receipts = Self::build(record, manifest, adapter_id, port, peak_bytes, peak_method,
            &destination, previous.as_ref())?;
        write_validation_receipt_to(&receipts.generation, &receipts.generation_path, package_dir)?;
        write_validation_receipt_to(&receipts.load, &receipts.load_path, package_dir)?;
        Ok(receipts)
    }
}
