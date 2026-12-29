// codechi:test zit
use super::*;
use crate::onnx_graph::model_naming_weights;

const BASE: [&str; 3] = ["member_manifest.json", "model.onnx", "tokenizer.json"];
const REFUSAL: &str = "invalid GLiClass finder member";

fn member(outer: &Path, model: &[u8], extra: &[&str]) -> std::path::PathBuf {
    let directory = outer.join("member");
    std::fs::create_dir_all(directory.join("sub")).unwrap();
    std::fs::write(outer.join("x.weights"), b"w").unwrap();
    std::fs::write(directory.join("sub/x.weights"), b"w").unwrap();
    std::fs::write(directory.join("model.onnx"), model).unwrap();
    for name in extra {
        std::fs::write(directory.join(name), b"{}").unwrap();
    }
    directory
}

#[test]
fn onnx_gliclass_member_files_names_the_member_files() {
    let outer = tempfile::tempdir().unwrap();
    let absolute = outer.path().join("x.weights");
    std::fs::write(&absolute, b"w").unwrap();
    let absolute = absolute.display().to_string();
    let both = ["member_manifest.json", "tokenizer.json"];
    let with_weights = ["member_manifest.json", "tokenizer.json", "w.weights"];
    let rows: [(&str, Vec<u8>, &[&str], Result<Vec<&str>, &str>); 12] = [
        ("zero-byte model.onnx", vec![], &both, Ok(BASE.to_vec())),
        ("model.onnx not a ModelProto", b"not onnx".to_vec(), &both, Err(REFUSAL)),
        ("weights present", model_naming_weights("w.weights"), &with_weights,
            Ok(vec!["member_manifest.json", "model.onnx", "tokenizer.json", "w.weights"])),
        ("weights absent", model_naming_weights("w.weights"), &both, Err(REFUSAL)),
        ("parent traversal", model_naming_weights("../x.weights"), &both, Err(REFUSAL)),
        ("subdirectory", model_naming_weights("sub/x.weights"), &both, Err(REFUSAL)),
        ("backslash", model_naming_weights("sub\\x.weights"), &both, Err(REFUSAL)),
        ("absolute", model_naming_weights(&absolute), &both, Err(REFUSAL)),
        ("dot", model_naming_weights("."), &both, Err(REFUSAL)),
        ("empty location", model_naming_weights(""), &both, Err(REFUSAL)),
        ("no tokenizer.json", vec![], &["member_manifest.json"], Err(REFUSAL)),
        ("no member_manifest.json", vec![], &["tokenizer.json"], Err(REFUSAL)),
    ];
    for (index, (case, model, extra, expected)) in rows.into_iter().enumerate() {
        let directory = member(&outer.path().join(index.to_string()), &model, extra);
        let expected = expected.map(|names| names.into_iter().map(String::from).collect()).map_err(String::from);
        assert_eq!(onnx_gliclass_member_files(&directory), expected, "{case}");
    }
}
