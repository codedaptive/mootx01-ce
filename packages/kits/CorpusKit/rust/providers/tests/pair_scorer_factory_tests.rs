// codechi:test rit
//! `PairScorerFactory` failure contract: missing directory, vocab hash
//! mismatch, matching hash without a runtime / weights.
//!
//! Failure mode: an error of the wrong class (the coordinator's one stderr
//! line would then name the wrong cause), or the hash check running after
//! the runtime check.

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError};
use corpus_kit_providers::{PairScorerFactory, SpanEncoderFactory};

use crate::scratch;
use scratch::ScratchDir;

/// A fresh scratch directory, removed when the returned guard drops.
fn scratch_dir(tag: &str) -> ScratchDir {
    ScratchDir::new(&format!("pair-factory-{tag}"))
}

const VOCAB: &[u8] = b"[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n";

#[test]
fn missing_directory_is_model_unavailable() {
    let missing = std::env::temp_dir().join(format!("pair-factory-missing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&missing);
    match PairScorerFactory::make(&CrossEncoderProfile::minilm_l6(), &missing) {
        Err(EncoderError::ModelUnavailable(_)) => {}
        Ok(_) => panic!("factory must fail for a missing directory"),
        Err(other) => panic!("expected ModelUnavailable, got {other:?}"),
    }
}

#[test]
fn vocab_hash_disagreement_is_tokenizer_mismatch_with_real_digest() {
    let dir = scratch_dir("mismatch");
    std::fs::write(dir.join("vocab.txt"), VOCAB).unwrap();
    let result = PairScorerFactory::make(&CrossEncoderProfile::minilm_l6(), &dir);
    assert_eq!(
        result.err(),
        Some(EncoderError::TokenizerMismatch {
            expected: CrossEncoderProfile::minilm_l6().tokenizer_hash,
            actual: SpanEncoderFactory::hex_digest(VOCAB),
        })
    );
}

#[test]
fn matching_hash_without_weights_does_not_load() {
    let dir = scratch_dir("nomodel");
    std::fs::write(dir.join("vocab.txt"), VOCAB).unwrap();
    let profile = CrossEncoderProfile {
        tokenizer_hash: SpanEncoderFactory::hex_digest(VOCAB),
        ..CrossEncoderProfile::minilm_l6()
    };
    let result = PairScorerFactory::make(&profile, &dir);
    match result {
        Err(EncoderError::ModelUnavailable(_)) => {}
        Ok(_) => panic!("factory must not load without weights"),
        Err(other) => panic!("unexpected error class {other:?}"),
    }
}

/// The admission ledger is charged before the model loads: a ledger that refuses
/// stops the build with its own refusal, before the load would report the
/// missing weights.
#[test]
fn a_refusing_admission_ledger_stops_the_pair_build_before_the_model_loads() {
    use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PlacementUnit};
    use corpus_kit_providers::{PairScorerFactory, RuntimeModelAccountingContext, SpanEncoderFactory};
    let dir = ScratchDir::new("pair-refused");
    let vocab = b"[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n";
    std::fs::write(dir.join("vocab.txt"), vocab).unwrap();
    let profile = CrossEncoderProfile { tokenizer_hash: SpanEncoderFactory::hex_digest(vocab), ..CrossEncoderProfile::minilm_l6() };
    let refusing = RuntimeModelAccountingContext::new("refusing-ledger", |_estimate| Err("over budget".to_string()), |_id| {});
    let result = PairScorerFactory::make_with_runtime_accounting(&profile, &dir, &refusing, PlacementUnit::NeuralEngine);
    match result {
        Err(EncoderError::LoadFailed(reason)) => assert!(
            reason.contains("runtime resource admission failed") && reason.contains("over budget"), "{reason}"),
        Ok(_) => panic!("a refused program must not load"),
        Err(other) => panic!("the ledger's refusal must come first, got {other:?}"),
    }
}
