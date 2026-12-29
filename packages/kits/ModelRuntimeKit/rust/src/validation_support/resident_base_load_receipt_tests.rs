use serde_json::json;
use uuid::Uuid;
use crate::{PinnedFile, ResidentBaseAsset, ResidentBaseLoadRecord, ResidentBaseStep, RuntimeFailure};
use super::{resident_base_load_receipt, PeakMethod};

#[test]
fn load_receipt_preserves_fields_and_refuses_empty_files() {
    let mut record = ResidentBaseLoadRecord {
        kv_max: 128, prefill_input_length: 32, bound_adapter_input_count: 4,
        bound_adapter: "zero".into(), advertised_maximum_input: 96,
        run_id: Uuid::parse_str("ABCDEF01-2345-6789-ABCD-EF0123456789").unwrap(),
        assets: vec![
            ResidentBaseAsset {
                step: ResidentBaseStep::Prefill, path: "model.aimodel".into(), function: Some("start".into()),
                files: vec![
                    PinnedFile { path: "model.aimodel/model.mil".into(), sha256: "mil-digest".into(), bytes: 1 },
                    PinnedFile { path: "model.aimodel/weights/w.bin".into(), sha256: "weights-digest".into(), bytes: 2 },
                ],
            },
            ResidentBaseAsset {
                step: ResidentBaseStep::Decode, path: "graph.onnx".into(), function: None,
                files: vec![PinnedFile { path: "graph.onnx".into(), sha256: "graph-digest".into(), bytes: 3 }],
            },
        ],
    };
    assert_eq!(resident_base_load_receipt("test", &record, 8, "checkpoint", 4096, PeakMethod::VmHwm), Ok(json!({
        "schema": "resident-base-load-v3", "port": "test", "kv_max": 128, "prefill_input_length": 32,
        "declared_precision": "fp16", "bound_adapter_input_count": 4, "adapter_inputs": 8,
        "bound_adapter": "zero", "advertised_maximum_input": 96, "checkpoint_sha256": "checkpoint",
        "assets": [
            {"step": "prefill", "path": "model.aimodel", "function": "start", "files": [
                {"path": "model.aimodel/model.mil", "sha256": "mil-digest"},
                {"path": "model.aimodel/weights/w.bin", "sha256": "weights-digest"}
            ]},
            {"step": "decode", "path": "graph.onnx", "files": [
                {"path": "graph.onnx", "sha256": "graph-digest"}
            ]}
        ],
        "run_id": "abcdef01-2345-6789-abcd-ef0123456789", "peak_bytes": 4096, "peak_method": "vm_hwm"
    })));
    record.assets[1].files.clear();
    assert_eq!(resident_base_load_receipt("test", &record, 8, "checkpoint", 4096, PeakMethod::VmHwm),
        Err(RuntimeFailure::AssetMismatch));
}
