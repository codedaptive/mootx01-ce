// codechi:test zit
use super::*;
use crate::arctic_selector::template_directory_digest;
use crate::onnx_graph::model_naming_weights;
use serde_json::{json, Value};

type Edit = fn(&Path, &mut Value, &mut String);

const VOCAB: &str = "[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\nworld\n";
const RECEIPT: &str = r#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#;
const MISMATCH: &str = "assetMismatch";
const DIGEST: &str = "selector template digest mismatch";
const OUTPUT: &str = "selector output does not match its heads";
const POLICY: &str = "selector threshold or top_k out of range";

fn selector(directory: &Path, edit: Edit) -> String {
    let templates = directory.join("templates");
    std::fs::create_dir_all(&templates).unwrap();
    std::fs::write(templates.join("birthday.json"), br#"{"template":"birthday"}"#).unwrap();
    std::fs::write(templates.join("age.json"), br#"{"template":"age"}"#).unwrap();
    std::fs::write(templates.join("notes.txt"), b"not a template").unwrap();
    std::fs::write(directory.join("vocab.txt"), VOCAB).unwrap();
    std::fs::write(directory.join("model.onnx"), b"").unwrap();
    std::fs::write(directory.join("model.onnx.export-receipt.json"), RECEIPT).unwrap();
    let mut digest = template_directory_digest(&templates).unwrap();
    let mut manifest = json!({"schema_version": 1, "architecture": "arctic-cls-multihead-v1",
        "template_sha256": digest, "sequence_lengths": [512],
        "heads": {"categories": {"kind": "multilabel", "labels": ["age", "birthday"]}},
        "output": {"name": "logits", "width": 2, "heads": [{"name": "categories", "width": 2, "columns": [0, 2]}]}});
    edit(directory, &mut manifest, &mut digest);
    if !manifest.is_null() {
        std::fs::write(directory.join("selector_manifest.json"), manifest.to_string()).unwrap();
    }
    digest
}

fn remove(directory: &Path, name: &str) {
    std::fs::remove_file(directory.join(name)).unwrap();
}

#[test]
fn onnx_arctic_selector_files_names_the_selector_files() {
    let outer = tempfile::tempdir().unwrap();
    let full = vec!["selector_manifest.json", "templates/age.json", "templates/birthday.json", "vocab.txt",
        "model.onnx", "w.weights", "model.onnx.export-receipt.json"];
    let bare = vec!["selector_manifest.json", "templates/age.json", "templates/birthday.json", "vocab.txt",
        "model.onnx", "model.onnx.export-receipt.json"];
    let missing = std::fs::read(outer.path().join("selector_manifest.json")).unwrap_err().to_string();
    let rows: [(&str, Edit, Result<Vec<&str>, &str>); 20] = [
        ("weights present", |d, _, _| {
            std::fs::write(d.join("model.onnx"), model_naming_weights("w.weights")).unwrap();
            std::fs::write(d.join("w.weights"), b"w").unwrap();
        }, Ok(full)),
        ("no weights", |_, _, _| {}, Ok(bare.clone())),
        ("stray reference.json", |d, _, _| std::fs::write(d.join("reference.json"), b"{}").unwrap(), Ok(bare)),
        ("manifest missing", |_, m, _| *m = Value::Null, Err(missing.as_str())),
        ("sequence lengths", |_, m, _| m["sequence_lengths"] = json!([256]),
            Err("selector sequence lengths must be [512]")),
        ("schema", |_, m, _| m["schema_version"] = json!(2), Err("unsupported Arctic selector package manifest")),
        ("caller digest differs", |_, _, digest| *digest = "0".repeat(64), Err(DIGEST)),
        ("short caller digest", |_, m, digest| {
            digest.truncate(63);
            m["template_sha256"] = json!(digest);
        }, Err(DIGEST)),
        ("non-hex caller digest", |_, m, digest| {
            *digest = "g".repeat(64);
            m["template_sha256"] = json!(digest);
        }, Err(DIGEST)),
        ("template bytes", |d, _, _| std::fs::write(d.join("templates/age.json"), b"{}").unwrap(),
            Err("selector package template bytes mismatch")),
        ("threshold", |_, m, _| m["threshold"] = json!(1.5), Err(POLICY)),
        ("top_k", |_, m, _| m["top_k"] = json!(0), Err(POLICY)),
        ("categories head missing", |_, m, _| m["heads"] = json!({}), Err("selector missing category head")),
        ("output width", |_, m, _| m["output"]["width"] = json!(3), Err(OUTPUT)),
        ("output head columns", |_, m, _| m["output"]["heads"][0]["columns"] = json!([1, 3]), Err(OUTPUT)),
        ("model absent", |d, _, _| remove(d, "model.onnx"), Err(MISMATCH)),
        ("weights absent", |d, _, _| std::fs::write(d.join("model.onnx"), model_naming_weights("w.weights")).unwrap(),
            Err(MISMATCH)),
        ("receipt absent", |d, _, _| remove(d, "model.onnx.export-receipt.json"),
            Ok(vec!["selector_manifest.json", "templates/age.json", "templates/birthday.json", "vocab.txt", "model.onnx"])),
        ("receipt is a directory", |d, _, _| {
            remove(d, "model.onnx.export-receipt.json");
            std::fs::create_dir(d.join("model.onnx.export-receipt.json")).unwrap();
        }, Err("unsupportedPackage")),
        ("vocab missing [CLS]", |d, _, _| std::fs::write(d.join("vocab.txt"), "[PAD]\n[UNK]\n[SEP]\nhello\n").unwrap(),
            Err("selector vocabulary invalid")),
    ];
    for (index, (case, edit, expected)) in rows.into_iter().enumerate() {
        let directory = outer.path().join(index.to_string());
        let digest = selector(&directory, edit);
        let expected = expected.map(|names| names.into_iter().map(String::from).collect()).map_err(String::from);
        assert_eq!(onnx_arctic_selector_files(&directory, &digest), expected, "{case}");
    }
}
