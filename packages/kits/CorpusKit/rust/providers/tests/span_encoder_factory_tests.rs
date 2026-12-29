// codechi:test rit
//! `SpanEncoderFactory` failure contract: missing directory, vocab hash
//! mismatch, matching hash without a runtime / weights.
//!
//! Failure mode: a throw of the wrong class (the coordinator's one stderr
//! line would then name the wrong cause), or the hash check running after
//! the runtime check.

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling};
use corpus_kit_providers::SpanEncoderFactory;

use crate::scratch;
use scratch::ScratchDir;

/// A fresh scratch directory, removed when the returned guard drops.
fn scratch_dir(tag: &str) -> ScratchDir {
    ScratchDir::new(&format!("enc-factory-{tag}"))
}

const VOCAB: &[u8] = b"[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n";

#[test]
fn missing_directory_is_model_unavailable() {
    let missing = std::env::temp_dir().join(format!("enc-factory-missing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&missing);
    match SpanEncoderFactory::make(&EncoderModelSpec::floor(), &missing) {
        Err(EncoderError::ModelUnavailable(_)) => {}
        Ok(_) => panic!("factory must fail for a missing directory"),
        Err(other) => panic!("expected ModelUnavailable, got {other:?}"),
    }
}

#[test]
fn vocab_hash_disagreement_is_tokenizer_mismatch_with_real_digest() {
    let dir = scratch_dir("mismatch");
    std::fs::write(dir.join("vocab.txt"), VOCAB).unwrap();
    let result = SpanEncoderFactory::make(&EncoderModelSpec::floor(), &dir);
    assert_eq!(
        result.err(),
        Some(EncoderError::TokenizerMismatch {
            expected: EncoderModelSpec::floor().tokenizer_hash,
            actual: SpanEncoderFactory::hex_digest(VOCAB),
        })
    );
}

#[test]
fn matching_hash_without_weights_does_not_load() {
    let dir = scratch_dir("nomodel");
    std::fs::write(dir.join("vocab.txt"), VOCAB).unwrap();
    let spec = EncoderModelSpec {
        tokenizer_hash: SpanEncoderFactory::hex_digest(VOCAB),
        ..EncoderModelSpec::floor()
    };
    let result = SpanEncoderFactory::make(&spec, &dir);
    match result {
        Err(EncoderError::ModelUnavailable(_)) | Err(EncoderError::LoadFailed(_)) => {}
        Ok(_) => panic!("factory must not load without weights"),
        Err(other) => panic!("unexpected error class {other:?}"),
    }
}

#[test]
fn cls_pooling_reaches_model_load_or_runtime_unavailable() {
    let dir = scratch_dir("cls");
    std::fs::write(dir.join("vocab.txt"), VOCAB).unwrap();
    let spec = EncoderModelSpec {
        tokenizer_hash: SpanEncoderFactory::hex_digest(VOCAB),
        pooling: Pooling::Cls,
        ..EncoderModelSpec::floor()
    };
    let result = SpanEncoderFactory::make(&spec, &dir);
    match result {
        Err(EncoderError::LoadFailed(message)) => {
            assert!(
                !message.contains("pools by mean"),
                "stale CLS refusal: {message}"
            );
        }
        Err(EncoderError::ModelUnavailable(_)) => {}
        Ok(_) => panic!("factory must not load without model assets"),
        Err(other) => panic!("unexpected error class {other:?}"),
    }
}

/// The admission ledger is charged before the model loads: a ledger that refuses
/// stops the build with its own refusal, before the load would report the
/// missing weights, and nothing is left registered.
#[test]
fn a_refusing_admission_ledger_stops_the_build_before_the_model_loads() {
    use corpus_kit::encoder::PlacementUnit;
    use corpus_kit_providers::RuntimeModelAccountingContext;
    use std::sync::{Arc, Mutex};
    let dir = scratch_dir("refused");
    std::fs::write(dir.join("vocab.txt"), VOCAB).unwrap();
    let spec = EncoderModelSpec {
        tokenizer_hash: SpanEncoderFactory::hex_digest(VOCAB),
        ..EncoderModelSpec::floor()
    };
    let released = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&released);
    let refusing = RuntimeModelAccountingContext::new(
        "refusing-ledger",
        |_estimate| Err("over budget".to_string()),
        move |id| log.lock().unwrap().push(id),
    );
    let result = SpanEncoderFactory::make_with_batch_and_runtime_accounting(
        &spec, &dir, 64, 1, &refusing, PlacementUnit::NeuralEngine);
    match result {
        Err(EncoderError::LoadFailed(reason)) => assert!(
            reason.contains("runtime resource admission failed") && reason.contains("over budget"), "{reason}"),
        Ok(_) => panic!("a refused program must not load"),
        Err(other) => panic!("the ledger's refusal must come first, got {other:?}"),
    }
    assert!(released.lock().unwrap().is_empty(), "nothing was registered, so nothing is released");
}

#[test]
fn hex_digest_known_answer() {
    // sha256("abc") — the FIPS 180 known answer.
    assert_eq!(
        SpanEncoderFactory::hex_digest(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
