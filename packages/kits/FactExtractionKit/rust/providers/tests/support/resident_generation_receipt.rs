use model_runtime_kit::{ResidentBaseLoadRecord, RuntimeFailure};
use serde_json::{json, Value};

pub const RESIDENT_GENERATION_SCHEMA: &str = "resident-generation-v2";

pub fn resident_generation_run(
    record: &ResidentBaseLoadRecord, adapter_id: &str, port: &str, peak_bytes: i64, peak_method: &str,
) -> Result<Value, String> {
    let mut assets = Vec::with_capacity(record.assets.len());
    for asset in &record.assets {
        if asset.files.is_empty() { return Err(RuntimeFailure::AssetMismatch.to_string()); }
        let files: Vec<Value> = asset.files.iter()
            .map(|file| json!({"path": file.path, "sha256": file.sha256})).collect();
        assets.push(json!({"step": asset.step.as_str(), "path": asset.path, "files": files}));
    }
    Ok(json!({
        "schema": RESIDENT_GENERATION_SCHEMA, "port": port, "run_id": record.run_id.to_string(),
        "assets": assets, "adapter_id": adapter_id, "peak_bytes": peak_bytes, "peak_method": peak_method,
    }))
}

pub fn resident_generation_merged(previous: Option<&Value>, run: &Value) -> Value {
    let compatible = |entry: &Value| entry["schema"] == RESIDENT_GENERATION_SCHEMA && entry["port"] == run["port"];
    let mut runs: Vec<_> = previous.filter(|entry| compatible(entry))
        .and_then(|entry| entry["runs"].as_array()).into_iter().flatten().rev()
        .filter(|entry| compatible(entry) && entry["run_id"] != run["run_id"])
        .take(2).cloned().collect();
    runs.reverse();
    runs.push(run.clone());
    let mut merged = run.clone();
    merged["summary"] = json!({
        "runs": runs.len(), "complete": runs.len() == 3,
        "peak_bytes_max": runs.iter().filter_map(|entry| entry["peak_bytes"].as_i64()).max(),
        "peak_method": run["peak_method"],
        "run_ids": runs.iter().map(|entry| &entry["run_id"]).collect::<Vec<_>>(),
    });
    merged["runs"] = Value::Array(runs);
    merged
}
