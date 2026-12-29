use serde::Deserialize;
use std::{fs, path::{Path, PathBuf}};
use tokenizers::Tokenizer;

#[derive(Deserialize)]
struct Fixture { cases: Vec<Case> }

#[derive(Deserialize)]
struct Case { name: String, text: String, ids: Vec<u32>, decoded: String }

fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance")
}

fn cases() -> Vec<Case> {
    serde_json::from_slice::<Fixture>(&fs::read(directory().join("nuextract_qwen_parity_v1.json")).unwrap()).unwrap().cases
}

fn mini() -> Tokenizer {
    Tokenizer::from_file(directory().join("nuextract_qwen_tokenizer_mini_v1.json")).unwrap()
}

#[test]
fn nuextract_qwen_encode_matches_reference() {
    let tokenizer = mini();
    let failures: Vec<_> = cases().into_iter().filter_map(|row| {
        (tokenizer.encode(row.text.as_str(), false).unwrap().get_ids() != row.ids).then_some(row.name)
    }).collect();
    assert!(failures.is_empty(), "encode mismatches: {failures:?}");
}

#[test]
fn nuextract_qwen_decode_matches_reference() {
    let tokenizer = mini();
    let failures: Vec<_> = cases().into_iter().filter_map(|row| {
        (tokenizer.decode(&row.ids, true).unwrap() != row.decoded).then_some(row.name)
    }).collect();
    assert!(failures.is_empty(), "decode mismatches: {failures:?}");
}
