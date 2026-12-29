use fact_extraction_kit_providers::test_support::model_naming_weights;
use super::MEMBER_RECEIPT;
use sha2::{Digest, Sha256};
use std::path::Path;

#[cfg(any(test, feature="test-support"))]
pub(in crate::process_model_runtime) fn test_package(root: &Path) -> (std::path::PathBuf, String) {
    let dir = root.join("finders");
    std::fs::create_dir_all(dir.join("templates")).unwrap();
    let templates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates");
    let mut files = serde_json::Map::new();
    let mut identity = String::new();
    for name in ["age.json", "event.json"] {
        let text = std::fs::read(templates.join(name)).unwrap();
        std::fs::write(dir.join("templates").join(name), &text).unwrap();
        let sha = format!("{:x}", Sha256::digest(&text));
        identity += &format!("{name}\t{sha}\n");
        files.insert(name.into(), sha.into());
    }
    let digest = format!("{:x}", Sha256::digest(identity.as_bytes()));
    let group = |variant: &str, model: &str, template: &str| serde_json::json!({
        "variants": [{"id": variant, "model": model}], "templates": [template], "trusted": {template: variant},
        "cut": {variant: {template: {"byte": 128}}},
        "curves": {"K": 330, "KF": 330, "L_table": {variant: {template: (0..256).collect::<Vec<u16>>()}}}});
    let router = serde_json::to_vec(&serde_json::json!({"schema_version": 1, "threshold_mode": "bins", "ceiling": 10,
        "groups": {"factoid": group("factoid_gliclass_plain", "gliclass", "age"),
                   "fact": group("fact_arctic_plain", "arctic", "event")}})).unwrap();
    std::fs::write(dir.join("router_config.json"), &router).unwrap();
    let manifest = serde_json::json!({
        "schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": digest,
        "template_files_sha256": files, "template_identity_format": "filename-tab-sha256-newline-v1",
        "router_config_sha256": format!("{:x}", Sha256::digest(&router)),
        "finders": {
            "factoid": {"labels": ["age"], "label_texts": {"age": "age: the stated age of a person in years"},
                        "variants": {"factoid_gliclass_plain": ["factoid_gliclass"]}},
            "fact": {"labels": ["event"], "label_texts": {"event": "event: a completed personal event or experience"},
                     "variants": {"fact_arctic_plain": ["fact_arctic"]}}
        }
    });
    std::fs::write(dir.join("selector_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    std::fs::write(dir.join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n").unwrap();
    let float16 = |name: &str| serde_json::json!({"name": name, "dtype": "Float16"});
    let members = [
        ("factoid_gliclass", serde_json::json!({"schema_version": 2, "architecture": "gliclass-finder-member-v1",
            "runtime": "gliclass-onnx", "class_token_pooling": "average", "labels": ["age"], "max_labels": 1, "sequence_length": 1088, "temperature": 1.44,
            "inputs": [
                {"name": "input_high", "dtype": "Float16"}, {"name": "input_mid", "dtype": "Float16"},
                {"name": "input_low", "dtype": "Float16"}, {"name": "attention_mask", "dtype": "Float16"},
                {"name": "label_pool", "dtype": "Float16"}],
            "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}})),
        ("fact_arctic", serde_json::json!({"schema_version": 1, "architecture": "arctic-finder-member-v1",
            "heads": {"categories": {"kind": "multilabel", "labels": ["event"]}}, "head_hidden_size": 8, "temperature": 0.75,
            "inputs": [float16("input_high"), float16("input_mid"), float16("input_low"), float16("attention_mask")],
            "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"},
            "output": {"name": "logits", "width": 1, "heads": [{"name": "categories", "width": 1, "columns": [0, 1]}]}})),
    ];
    for (name, member) in members {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("member_manifest.json"), serde_json::to_vec(&member).unwrap()).unwrap();
        if name == "fact_arctic" {
            std::fs::write(dir.join(name).join("model.onnx"), model_naming_weights("model.onnx.data")).unwrap();
            std::fs::write(dir.join(name).join("model.onnx.data"), "onnx weights").unwrap();
            std::fs::write(dir.join(name).join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nevent\n").unwrap();
        } else {
            std::fs::write(dir.join(name).join("model.onnx"), "placeholder").unwrap();
            std::fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../FactExtractionKit/Tests/Conformance/gliclass_tokenizer_v1.json"),
                dir.join(name).join("tokenizer.json"),
            )
            .unwrap();
        }
        std::fs::write(dir.join(name).join("export-receipt.json"), MEMBER_RECEIPT).unwrap();
    }
    (dir, digest)
}
