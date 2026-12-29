pub fn write_lattice_config(root: &std::path::Path) {
    let folder = root.join("lattice-classifier");
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["model.onnx", "FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5.weights", "tokenizer.json"] {
        std::fs::write(folder.join(name), format!("fixture {name}")).unwrap();
    }
    std::fs::write(folder.join("model.onnx.export-receipt.json"),
        br#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#).unwrap();
    std::fs::write(root.join("config.json"), serde_json::to_vec(&serde_json::json!({
        "fact_extraction": {"classifier_onnx_asset": folder.join("model.onnx"), "classifier_version": "v1"},
        "fdc_scoring": {"enabled": true, "profile_id": "p", "policy_revision": "r", "minimum_score": 0.5, "quality_rank": 1}
    })).unwrap()).unwrap();
}
