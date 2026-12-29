// codechi:test zut
use std::path::{Path, PathBuf};
use std::str::FromStr;

use sha2::{Digest, Sha256};
use tokenizers::Tokenizer;

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    text: String,
    ids: Vec<u32>,
}

#[derive(serde::Deserialize)]
struct Vector {
    vocab_sha256: String,
    tokenizer_config: serde_json::Value,
    cases: Vec<Case>,
}

/// `CorpusKit/` from this crate's manifest directory (`CorpusKit/rust-providers/`).
fn corpus_kit_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn load_vector() -> Vector {
    let path = corpus_kit_dir().join("Tests/Conformance/wordpiece_reference_v1.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("failed to parse {}: {e}", path.display()))
}

/// The vendored vocabulary the Swift test bundle also loads. Missing or a
/// different hash fails the test: the pinned ids are only meaningful over the
/// exact vocabulary they were generated with.
fn load_vocab(expected_sha256: &str) -> Vec<String> {
    let path = corpus_kit_dir().join("Tests/Fixtures/encoder-models/minilm-l6-v2-w60/vocab.txt");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let digest: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, expected_sha256, "{} is not the vocabulary the vector was generated with", path.display());
    String::from_utf8(bytes).expect("vocab.txt is UTF-8").lines().map(str::to_owned).collect()
}

/// The reference `tokenizer.json`: the vector's `tokenizer_config` with the
/// vocabulary inserted as `model.vocab` (piece to line index).
fn reference_tokenizer_json(vector: &Vector) -> String {
    let vocab = load_vocab(&vector.vocab_sha256);
    let mut config = vector.tokenizer_config.clone();
    let table: serde_json::Map<String, serde_json::Value> = vocab
        .iter()
        .enumerate()
        .map(|(id, piece)| (piece.clone(), serde_json::Value::from(id as u64)))
        .collect();
    config["model"]["vocab"] = serde_json::Value::Object(table);
    config.to_string()
}

/// The reference tokenizer: the reference `tokenizer.json` deserialised
/// through the same `Tokenizer` path the product uses for a shipped file, with
/// literal special-token text read as ordinary text.
fn reference_tokenizer(vector: &Vector) -> Tokenizer {
    let mut tokenizer = Tokenizer::from_str(&reference_tokenizer_json(vector))
        .unwrap_or_else(|e| panic!("building the reference tokenizer: {e}"));
    tokenizer.set_encode_special_tokens(true);
    tokenizer
}

#[test]
fn every_case_matches_the_reference_ids() {
    let vector = load_vector();
    assert!(!vector.cases.is_empty(), "vector has no cases");
    let tokenizer = reference_tokenizer(&vector);
    let mismatches: Vec<String> = vector
        .cases
        .iter()
        .filter_map(|case| {
            let ids = tokenizer
                .encode(case.text.as_str(), true)
                .unwrap_or_else(|e| panic!("{}: encode failed: {e}", case.name))
                .get_ids()
                .to_vec();
            (ids != case.ids).then(|| format!("{}: got {ids:?}, expected {:?}", case.name, case.ids))
        })
        .collect();
    assert!(mismatches.is_empty(), "reference id mismatches:\n{}", mismatches.join("\n"));
}
