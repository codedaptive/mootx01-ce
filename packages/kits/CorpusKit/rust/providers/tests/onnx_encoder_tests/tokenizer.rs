// codechi:test zit
//! The ONNX tokenizer's BERT form and its reference vectors.

use std::path::Path;

use corpus_kit_providers::onnx_tokenizer::OnnxTokenizer;

use super::support::*;

#[test]
fn the_tokenizer_over_a_vocabulary_has_the_bert_form() {
    let dir = scratch("vocab");
    let vocab = write_small_vocab(&dir);
    let tokenizer = OnnxTokenizer::from_vocabulary(&vocab, 8).unwrap();
    assert_eq!(tokenizer.pad_id(), 0);
    // lowercase, WordPiece with ## continuation, [UNK] for an unknown word,
    // [CLS] … [SEP] around.
    assert_eq!(tokenizer.encode("The API timeout is 30 seconds").unwrap(), [2, 4, 5, 6, 7, 8, 9, 3], "truncated to 8 with [SEP] kept");
    assert_eq!(tokenizer.encode("api zebra").unwrap(), [2, 5, 1, 3]);
    let pair = tokenizer.encode_pair("what is", "paris").unwrap();
    assert_eq!(pair.ids, [2, 15, 8, 3, 11, 3]);
    assert_eq!(pair.type_ids, [0, 0, 0, 0, 1, 1]);
    // Longest-first truncation of the pair keeps both sides.
    let long = tokenizer.encode_pair("the api time is 30 seconds", "paris capital of france").unwrap();
    assert_eq!(long.ids.len(), 8);
    assert!(long.type_ids.iter().any(|&t| t == 1) && long.type_ids.iter().any(|&t| t == 0));
}

/// SPEC:2140; twin: WordPieceReferenceTests.everyCaseMatchesTheReferenceIDs.
#[test]
fn wordpiece_ids_match_every_case() {
    use sha2::{Digest, Sha256};

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let fixture: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../../Tests/Conformance/wordpiece_reference_v1.json"
    )).unwrap();
    let vocab = root.join("Tests/Fixtures/encoder-models/minilm-l6-v2-w60/vocab.txt");
    let digest: String = Sha256::digest(std::fs::read(&vocab).unwrap())
        .iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, fixture["vocab_sha256"].as_str().unwrap());
    let tokenizer = OnnxTokenizer::from_vocabulary(&vocab, fixture["max_tokens"].as_u64().unwrap() as usize).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let expected: Vec<u32> = serde_json::from_value(case["ids"].clone()).unwrap();
        assert_eq!(tokenizer.encode(case["text"].as_str().unwrap()).unwrap(), expected, "{}", case["name"]);
    }
}

/// CROSSENCODER_SPEC:155-159; twin: PairTokenizerTests shared tokenizer parity.
#[test]
fn reference_pairs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let fixture: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../../../SynapseKit/Tests/Fixtures/encoder/cross_encoder_tokenizer_parity.json"
    )).unwrap();
    let vocab = root.join("Tests/Fixtures/encoder-models/minilm-l6-v2-w60/vocab.txt");
    let pairs = fixture["pairs"].as_array().unwrap();
    assert!(!pairs.is_empty());
    for pair in pairs {
        let max_length = pair["max_length"].as_u64().unwrap_or(512) as usize;
        let tokenizer = OnnxTokenizer::from_vocabulary(&vocab, max_length).unwrap();
        let query = fixture["texts"][pair["query"].as_str().unwrap()].as_str().unwrap();
        let span = fixture["texts"][pair["span"].as_str().unwrap()].as_str().unwrap();
        let expected: Vec<u32> = serde_json::from_value(pair["ids"].clone()).unwrap();
        let tokens = tokenizer.encode_pair(query, span).unwrap();
        assert_eq!(tokens.ids, expected, "{}", pair["name"]);
        let query_count = pair["query_token_count"].as_u64().unwrap() as usize;
        let span_count = pair["span_token_count"].as_u64().unwrap() as usize;
        assert_eq!(tokens.type_ids, [vec![0; query_count], vec![1; span_count]].concat(), "{}", pair["name"]);
    }
}
