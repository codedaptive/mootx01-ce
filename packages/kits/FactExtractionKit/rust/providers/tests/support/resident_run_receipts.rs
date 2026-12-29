use crate::resident_generation_receipt::{resident_generation_merged, resident_generation_run};
use model_runtime_kit::validation_support::{resident_base_load_receipt, PeakMethod};
use model_runtime_kit::{LoraBaseManifest, ResidentBaseLoadRecord};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub struct ResidentRunReceipts {
    pub generation: Value,
    pub generation_path: PathBuf,
    pub load: Value,
    pub load_path: PathBuf,
}

impl ResidentRunReceipts {
    pub fn build(
        record: &ResidentBaseLoadRecord, manifest: &LoraBaseManifest, adapter_id: &str, port: &str,
        peak_bytes: i64, peak_method: PeakMethod, destination: &Path, previous: Option<&Value>,
    ) -> Result<Self, String> {
        let run = resident_generation_run(record, adapter_id, port, peak_bytes, peak_method.as_str())?;
        Ok(Self {
            generation: resident_generation_merged(previous, &run),
            generation_path: destination.to_path_buf(),
            load: resident_base_load_receipt(port, record, manifest.adapter_inputs.len(),
                &manifest.checkpoint_sha256, peak_bytes, peak_method).map_err(|failure| failure.to_string())?,
            load_path: destination.with_file_name(format!("moot-resident-base-load-{port}-{}.json", record.run_id)),
        })
    }
}
