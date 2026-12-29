//! The recall-compression settings fixture: installed-file stand-ins and the
//! `recall_compression` block that names them. Shared by the builder's in-lib
//! tests and the recall install test in rust/tests/integration. Dev-only, not
//! product API: compiled only under cfg(test) or the dev-only `test-seams` feature.

use serde_json::json;
use std::path::Path;

pub fn fixture_at(root: &Path) -> serde_json::Value {
    // None of these fixtures is executable: descriptor construction must be lazy.
    for name in ["model.onnx", "tokenizer.json", "cl100k_base.tiktoken", "ort-library"] {
        std::fs::write(root.join(name), format!("fixture {name}")).unwrap();
    }
    std::fs::write(root.join("model.onnx.export-receipt.json"),
        r#"{"schema_version":1,"measured_peak_bytes":600000000}"#).unwrap();
    json!({"enabled":true,"model":"mbert","version":"test-checkpoint",
        "onnx_model":root.join("model.onnx"),"tokenizer_json":root.join("tokenizer.json"),
        "budget_tokenizer":root.join("cl100k_base.tiktoken"),"ort_library":root.join("ort-library")})
}
