use crate::resident_generation_record::record;
use crate::resident_run_receipts::ResidentRunReceipts;
use model_runtime_kit::{validation_support::PeakMethod, LoraBaseManifest};
use serde_json::{json, Value};
use std::fs;

#[test]
fn resident_run_receipts_do_not_overwrite() {
    let manifest = LoraBaseManifest::from_slice(br#"{
        "checkpoint_sha256":"1111111111111111111111111111111111111111111111111111111111111111",
        "adapter_inputs":[
            {"name":"a0","layer":0,"projection":"q","role":"A","shape":[2,3],"dtype":"float16"},
            {"name":"b0","layer":0,"projection":"q","role":"B","shape":[4,2],"dtype":"float16"}
        ]
    }"#).unwrap();
    let output = tempfile::tempdir().unwrap();
    let package = tempfile::tempdir().unwrap();
    let destination = output.path().join("moot-resident-generation-rust.json");
    let first = record();
    let mut second = record();
    second.run_id = "AABBCCDD-0000-4000-8000-000000000002".parse().unwrap();
    let a = ResidentRunReceipts::write(&first, &manifest, "zero", "rust", 1234,
        PeakMethod::PhysFootprint, Some(destination.as_os_str()), output.path(), package.path()).unwrap();
    let b = ResidentRunReceipts::write(&second, &manifest, "zero", "rust", 5678,
        PeakMethod::PhysFootprint, Some(destination.as_os_str()), output.path(), package.path()).unwrap();
    assert_eq!(a.generation_path, destination);
    assert_eq!(b.generation_path, destination);
    assert_ne!(a.load_path, destination);
    assert_ne!(b.load_path, destination);
    assert_ne!(a.load_path, b.load_path);
    let load_a: Value = serde_json::from_slice(&fs::read(&a.load_path).unwrap()).unwrap();
    let load_b: Value = serde_json::from_slice(&fs::read(&b.load_path).unwrap()).unwrap();
    assert_eq!(load_a["run_id"], "aabbccdd-0000-4000-8000-000000000001");
    assert_eq!(load_b["run_id"], "aabbccdd-0000-4000-8000-000000000002");
    let generation: Value = serde_json::from_slice(&fs::read(&destination).unwrap()).unwrap();
    assert_eq!(generation["schema"], "resident-generation-v2");
    assert_eq!(generation["summary"]["runs"], 2);
    assert_eq!(generation["summary"]["run_ids"], json!([
        "aabbccdd-0000-4000-8000-000000000001", "aabbccdd-0000-4000-8000-000000000002"
    ]));
}
