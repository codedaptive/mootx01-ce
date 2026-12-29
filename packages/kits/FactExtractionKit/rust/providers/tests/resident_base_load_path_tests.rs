use crate::resident_generation_record::record;
use crate::resident_run_receipts::ResidentRunReceipts;
use model_runtime_kit::{validation_support::PeakMethod, LoraBaseManifest, RuntimeFailure};
use serde_json::json;
use std::path::Path;

#[test]
fn resident_run_receipts_pair_run_and_paths() {
    let manifest = LoraBaseManifest::from_slice(br#"{
        "checkpoint_sha256":"1111111111111111111111111111111111111111111111111111111111111111",
        "adapter_inputs":[
            {"name":"a0","layer":0,"projection":"q","role":"A","shape":[2,3],"dtype":"float16"},
            {"name":"b0","layer":0,"projection":"q","role":"B","shape":[4,2],"dtype":"float16"}
        ]
    }"#).unwrap();
    let destination = Path::new("/tmp/x/moot-resident-generation-rust.json");
    let receipts = ResidentRunReceipts::build(&record(), &manifest, "zero", "rust", 1234,
        PeakMethod::PhysFootprint, destination, None).unwrap();
    assert_eq!(receipts.generation_path, destination);
    assert_eq!(receipts.load_path, Path::new("/tmp/x/moot-resident-base-load-rust-aabbccdd-0000-4000-8000-000000000001.json"));
    assert_ne!(receipts.load_path, receipts.generation_path);
    assert_eq!(receipts.load["schema"], "resident-base-load-v3");
    assert_eq!(receipts.load["run_id"], "aabbccdd-0000-4000-8000-000000000001");
    assert_eq!(receipts.generation["run_id"], "aabbccdd-0000-4000-8000-000000000001");
    assert_eq!(receipts.generation["adapter_id"], "zero");
    assert_eq!(receipts.load["adapter_inputs"], 2);
    assert_eq!(receipts.load["checkpoint_sha256"], "1111111111111111111111111111111111111111111111111111111111111111");
    assert_eq!(receipts.generation["assets"], json!([
        {"step":"prefill","path":"prefill.onnx","files":[{"path":"prefill.onnx","sha256":"aaa"}]},
        {"step":"decode","path":"decode.aimodel","files":[
            {"path":"decode.aimodel/model.mil","sha256":"bbb"},
            {"path":"decode.aimodel/weights/weight.bin","sha256":"ccc"}]}
    ]));
    for (load, generation) in receipts.load["assets"].as_array().unwrap().iter()
        .zip(receipts.generation["assets"].as_array().unwrap()) {
        for key in ["step", "path", "files"] {
            assert_eq!(load[key], generation[key]);
        }
    }
    assert_eq!(receipts.load["assets"].as_array().unwrap().len(), 2);
    for index in [0, 1] {
        let mut missing = record();
        missing.assets[index].files.clear();
        assert_eq!(ResidentRunReceipts::build(&missing, &manifest, "zero", "rust", 1234,
            PeakMethod::PhysFootprint, destination, None).err(),
            Some(RuntimeFailure::AssetMismatch.to_string()), "asset {index}");
    }
}
