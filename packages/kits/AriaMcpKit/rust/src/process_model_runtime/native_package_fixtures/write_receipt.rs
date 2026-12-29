//! `write_receipt`, the Tiny's export receipt fixture. Dev-only, not product API.

use std::path::Path;
use serde_json::json;

pub fn write_receipt(dir:&Path,peak:i64) {
    std::fs::write(dir.join(model_runtime_kit::export_receipt::FILE_NAME),
        serde_json::to_vec(&json!({"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":peak})).unwrap()).unwrap();
}
