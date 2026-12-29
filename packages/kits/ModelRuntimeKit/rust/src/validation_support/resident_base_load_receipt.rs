use serde_json::{json, Value};
use crate::{ResidentBaseLoadRecord, RuntimeFailure};
use super::PeakMethod;

pub fn resident_base_load_receipt(
    port: &str,
    record: &ResidentBaseLoadRecord,
    adapter_inputs: usize,
    checkpoint_sha256: &str,
    peak_bytes: i64,
    peak_method: PeakMethod,
) -> Result<Value, RuntimeFailure> {
    let mut assets = Vec::with_capacity(record.assets.len());
    for asset in &record.assets {
        if asset.files.is_empty() { return Err(RuntimeFailure::AssetMismatch); }
        let files: Vec<Value> = asset.files.iter()
            .map(|file| json!({"path": file.path, "sha256": file.sha256})).collect();
        let mut row = json!({"step": asset.step.as_str(), "path": asset.path, "files": files});
        if let Some(function) = &asset.function { row["function"] = json!(function); }
        assets.push(row);
    }
    Ok(json!({
        "schema": "resident-base-load-v3", "port": port,
        "kv_max": record.kv_max, "prefill_input_length": record.prefill_input_length,
        "declared_precision": "fp16", "bound_adapter_input_count": record.bound_adapter_input_count,
        "adapter_inputs": adapter_inputs, "bound_adapter": record.bound_adapter,
        "advertised_maximum_input": record.advertised_maximum_input,
        "checkpoint_sha256": checkpoint_sha256, "assets": assets,
        "run_id": record.run_id.to_string(), "peak_bytes": peak_bytes,
        "peak_method": peak_method.as_str(),
    }))
}
