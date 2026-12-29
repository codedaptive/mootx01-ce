// codechi:test zit
use super::*;
use crate::onnx_arctic_member::test_support::{arctic_manifest, pinned_xlm_r_asset, VOCAB, WORD_PIECE_JSON};
use crate::onnx_graph::model_naming_weights;
use serde_json::{json, Value};

const REFUSAL: &str = "invalid Arctic finder member";

fn member(outer: &Path, model: &[u8], files: &[(&str, String)]) -> std::path::PathBuf {
    let directory = outer.join("member");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(outer.join("x.weights"), b"w").unwrap();
    std::fs::write(directory.join("model.onnx"), model).unwrap();
    for (name, text) in files {
        std::fs::write(directory.join(name), text).unwrap();
    }
    directory
}

fn manifest(edit: impl FnOnce(&mut Value)) -> (&'static str, String) {
    let mut value = arctic_manifest();
    edit(&mut value);
    ("member_manifest.json", value.to_string())
}

fn lowercase_float16(m: &mut Value) {
    for input in m["inputs"].as_array_mut().unwrap() {
        input["dtype"] = json!("float16");
    }
}

#[test]
fn onnx_arctic_member_files_names_the_member_files() {
    let outer = tempfile::tempdir().unwrap();
    let valid = || manifest(|_| {});
    let vocab = || ("vocab.txt", VOCAB.to_owned());
    let pinned = ("tokenizer.json", pinned_xlm_r_asset());
    let with_vocab = |edit: fn(&mut Value)| vec![manifest(edit), vocab()];
    let rows: [(&str, Vec<u8>, Vec<(&str, String)>, Result<Vec<&str>, &str>); 17] = [
        ("vocab.txt", vec![], vec![valid(), vocab()], Ok(vec!["member_manifest.json", "model.onnx", "vocab.txt"])),
        ("tokenizer.json", vec![], vec![valid(), pinned.clone()],
            Ok(vec!["member_manifest.json", "model.onnx", "tokenizer.json"])),
        ("weights present", model_naming_weights("w.weights"), vec![valid(), vocab(), ("w.weights", "w".into())],
            Ok(vec!["member_manifest.json", "model.onnx", "vocab.txt", "w.weights"])),
        ("weights absent", model_naming_weights("w.weights"), vec![valid(), vocab()], Err(REFUSAL)),
        ("parent traversal", model_naming_weights("../x.weights"), vec![valid(), vocab()], Err(REFUSAL)),
        ("both tokenizers", vec![], vec![valid(), vocab(), pinned.clone()], Err(REFUSAL)),
        ("no tokenizer", vec![], vec![valid()], Err(REFUSAL)),
        ("no member_manifest.json", vec![], vec![vocab()], Err(REFUSAL)),
        ("unpinned tokenizer.json", vec![], vec![valid(), ("tokenizer.json", WORD_PIECE_JSON.into())], Err(REFUSAL)),
        ("tokenizer.json not JSON", vec![], vec![valid(), ("tokenizer.json", "{".into())], Err(REFUSAL)),
        ("lowercase float16 inputs", vec![], with_vocab(lowercase_float16), Err(REFUSAL)),
        ("id_split without inputs", vec![],
            with_vocab(|m| { m["id_split"].as_object_mut().unwrap().remove("inputs"); }), Err(REFUSAL)),
        ("id_split base 256", vec![], with_vocab(|m| m["id_split"]["base"] = json!(256)), Err(REFUSAL)),
        ("manifest schema 3", vec![], with_vocab(|m| m["schema_version"] = json!(3)), Err(REFUSAL)),
        ("categories width not the label count", vec![],
            with_vocab(|m| m["output"]["heads"] = json!([{"name": "categories", "width": 1, "columns": [0, 1]}])),
            Err(REFUSAL)),
        ("no output block", vec![], with_vocab(|m| { m.as_object_mut().unwrap().remove("output"); }), Err(REFUSAL)),
        ("vocab.txt without [CLS]", vec![],
            vec![valid(), ("vocab.txt", "[PAD]\n[UNK]\n[SEP]\nhello\nworld\n".into())], Err(REFUSAL)),
    ];
    for (index, (case, model, files, expected)) in rows.into_iter().enumerate() {
        let directory = member(&outer.path().join(index.to_string()), &model, &files);
        let expected = expected.map(|names| names.into_iter().map(String::from).collect()).map_err(String::from);
        assert_eq!(onnx_arctic_member_files(&directory), expected, "{case}");
    }
}
