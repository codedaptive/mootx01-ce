use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use fact_extraction_kit_providers::cross_encoder_judge::{CrossEncoderJudge, CrossEncoderScorer};
use fact_extraction_kit_providers::cross_encoder_judge_text::length_refusal;
use fact_extraction_kit_providers::FactJudgePackage;
use std::sync::{Arc, Mutex};

use super::support::{fixture, manifest, package, tokenizer, vectors, DIGEST};
use crate::judge_candidate::judge_candidate as candidate;

struct Scores { values: Vec<f64>, calls: Mutex<Vec<(Vec<i64>, Vec<i64>)>> }
impl Scores {
    fn new(values: Vec<f64>) -> Self { Self { values, calls: Mutex::new(Vec::new()) } }
}
impl CrossEncoderScorer for Scores {
    fn p_true(&self, input_ids: &[i64], attention_mask: &[i64]) -> Result<f64, FactExtractionError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push((input_ids.to_vec(), attention_mask.to_vec()));
        Ok(self.values[(calls.len() - 1).min(self.values.len() - 1)])
    }
}

#[test]
fn over_limit_refused_before_scoring() {
    let v = vectors();
    let row = v.extra_cases.iter().find(|r| r.row_id == "extra:claim-over-limit").unwrap();
    assert!(row.over_limit);
    assert!(row.chunks.is_empty());
    for max in [512, 873] {
        let model = Arc::new(Scores::new(vec![0.5]));
        let judge = CrossEncoderJudge::new(tokenizer(), model.clone(), max);
        let reason = format!("cross-encoder judge: claim is 873 tokens with the pair's specials, leaving no premise token in the package's max_tokens {max}");
        assert_eq!(length_refusal(873, max), Some(reason.clone()));
        match judge.judge(&candidate(&row.claim), &row.text, &FactSourceAccess::LOCAL_ONLY) {
            Err(FactExtractionError::InferenceFailed(actual)) => assert_eq!(actual, reason),
            other => panic!("{other:?}"),
        }
        assert!(model.calls.lock().unwrap().is_empty());
    }
}

#[test]
fn over_limit_claim_loads_no_model() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let v = vectors();
    let row = v.extra_cases.iter().find(|r| r.row_id == "extra:claim-over-limit").unwrap();
    let loads = Arc::new(AtomicUsize::new(0));
    let model = Arc::new(Scores::new(vec![0.5]));
    let loader = {
        let loads = loads.clone();
        let model = model.clone();
        move || -> Result<Arc<dyn CrossEncoderScorer>, FactExtractionError> {
            loads.fetch_add(1, Ordering::SeqCst);
            Ok(model.clone())
        }
    };
    let judge = CrossEncoderJudge::lazy(tokenizer(), loader, 512);
    match judge.judge(&candidate(&row.claim), &row.text, &FactSourceAccess::LOCAL_ONLY) {
        Err(FactExtractionError::InferenceFailed(reason)) => assert_eq!(reason, "cross-encoder judge: claim is 873 tokens with the pair's specials, leaving no premise token in the package's max_tokens 512"),
        other => panic!("{other:?}"),
    }
    assert_eq!(loads.load(Ordering::SeqCst), 0);
    assert!(model.calls.lock().unwrap().is_empty());
    let fitting = FactJudgeCandidate { template: "event".into(), variant: None, fields: Default::default() };
    for expected_calls in [1, 2] {
        assert_eq!(judge.judge(&fitting, "A sentence.", &FactSourceAccess::LOCAL_ONLY).unwrap(), FactJudgment::Local { confidence: 0.5 });
        assert_eq!(loads.load(Ordering::SeqCst), 1);
        assert_eq!(model.calls.lock().unwrap().len(), expected_calls);
    }
}

#[test]
fn failed_model_load_is_kept() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let loads = Arc::new(AtomicUsize::new(0));
    let loader = {
        let loads = loads.clone();
        move || -> Result<Arc<dyn CrossEncoderScorer>, FactExtractionError> {
            loads.fetch_add(1, Ordering::SeqCst);
            Err(FactExtractionError::InvalidRequest("model load failed".into()))
        }
    };
    let judge = CrossEncoderJudge::lazy(tokenizer(), loader, 512);
    let fitting = FactJudgeCandidate { template: "event".into(), variant: None, fields: Default::default() };
    for _ in 0..2 {
        match judge.judge(&fitting, "A sentence.", &FactSourceAccess::LOCAL_ONLY) {
            Err(FactExtractionError::InvalidRequest(reason)) => assert_eq!(reason, "model load failed"),
            other => panic!("{other:?}"),
        }
        assert_eq!(loads.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn max_over_chunks_and_padded_feed() {
    let v = vectors();
    let row = v.extra_cases.iter().find(|r| r.row_id == "extra:multi-chunk").unwrap();
    assert_eq!(row.chunks.len(), 3);
    let model = Arc::new(Scores::new(vec![0.5, 0.9, 0.8]));
    let judge = CrossEncoderJudge::new(tokenizer(), model.clone(), 512);
    match judge.judge(&candidate(&row.claim), &row.text, &FactSourceAccess::LOCAL_ONLY).unwrap() {
        FactJudgment::Local { confidence } => assert!((confidence - 0.9).abs() < 1e-6),
        other => panic!("{other:?}"),
    }
    let calls = model.calls.lock().unwrap();
    assert_eq!(calls.len(), 3);
    for ((ids, mask), chunk) in calls.iter().zip(&row.chunks) {
        let mut expected_ids: Vec<i64> = chunk.input_ids.iter().copied().map(i64::from).collect();
        expected_ids.resize(512, 0);
        let mut expected_mask = vec![1; chunk.input_ids.len()];
        expected_mask.resize(512, 0);
        assert_eq!(*ids, expected_ids);
        assert_eq!(*mask, expected_mask);
    }
}

#[test]
fn invalid_probability_refused() {
    for value in [-0.0001, 1.0001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let model = Arc::new(Scores::new(vec![value]));
        let judge = CrossEncoderJudge::new(tokenizer(), model.clone(), 512);
        let c = FactJudgeCandidate { template: "event".into(), variant: None, fields: Default::default() };
        match judge.judge(&c, "A sentence.", &FactSourceAccess::LOCAL_ONLY) {
            Err(FactExtractionError::InferenceFailed(reason)) => assert_eq!(reason, "cross-encoder judge: P(true) is not a probability"),
            other => panic!("{other:?}"),
        }
        assert_eq!(model.calls.lock().unwrap().len(), 1);
    }
}

#[test]
fn scalar_probability_is_not_softmaxed() {
    let model = Arc::new(Scores::new(vec![0.25]));
    let judge = CrossEncoderJudge::new(tokenizer(), model.clone(), 512);
    let c = FactJudgeCandidate { template: "event".into(), variant: None, fields: Default::default() };
    assert_eq!(judge.judge(&c, "A sentence.", &FactSourceAccess::LOCAL_ONLY).unwrap(), FactJudgment::Local { confidence: 0.25 });
    assert_eq!(model.calls.lock().unwrap().len(), 1);
}

#[test]
fn probability_endpoints_are_accepted() {
    let c = FactJudgeCandidate { template: "event".into(), variant: None, fields: Default::default() };
    for value in [0.0, 1.0] {
        let model = Arc::new(Scores::new(vec![value]));
        let judge = CrossEncoderJudge::new(tokenizer(), model.clone(), 512);
        assert_eq!(judge.judge(&c, "A sentence.", &FactSourceAccess::LOCAL_ONLY).unwrap(), FactJudgment::Local { confidence: value });
        assert_eq!(model.calls.lock().unwrap().len(), 1);
    }
}

#[test]
fn changed_onnx_model_refused_before_first_score() {
    let dir = package(&fixture("cross_encoder_tokenizer_v1.json"), manifest());
    let package = FactJudgePackage::load(dir.path(), DIGEST).unwrap();
    std::fs::write(dir.path().join("model.onnx"), b"changed").unwrap();
    let c = FactJudgeCandidate { template: "event".into(), variant: None, fields: Default::default() };
    for _ in 0..2 {
        match package.judge.judge(&c, "A sentence.", &FactSourceAccess::LOCAL_ONLY) {
            Err(FactExtractionError::InvalidRequest(reason)) => assert_eq!(reason, "judge package files changed before the model loaded"),
            other => panic!("{other:?}"),
        }
    }
}
