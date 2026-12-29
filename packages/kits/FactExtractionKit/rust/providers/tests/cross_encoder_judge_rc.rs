// codechi:test rit
use fact_extraction_kit::{FactExtractionError, FactJudgeCandidate};
use fact_extraction_kit_providers::cross_encoder_judge::{CrossEncoderJudge, CrossEncoderScorer};
use model_runtime_kit::WalkFailure;
use std::sync::{Arc, Mutex};

fn tokenizer_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("tokenizer.json"), serde_json::to_vec(&super::cross_encoder_judge_conformance::minimal_tokenizer()).unwrap()).unwrap();
    dir
}

fn candidate() -> FactJudgeCandidate {
    FactJudgeCandidate { template: "a".into(), variant: None, fields: Default::default() }
}

struct FakeScorer {
    values: Vec<f64>,
    calls: Mutex<Vec<(Vec<i64>, Vec<i64>)>>,
}
impl FakeScorer {
    fn new(values: Vec<f64>) -> Self { Self { values, calls: Mutex::new(Vec::new()) } }
}
impl CrossEncoderScorer for FakeScorer {
    fn p_true(&self, ids: &[i64], mask: &[i64]) -> Result<f64, FactExtractionError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push((ids.to_vec(), mask.to_vec()));
        Ok(self.values[(calls.len() - 1).min(self.values.len() - 1)])
    }
}

#[test]
fn rc_load_verifies_the_files_then_opens_the_model() {
    let dir = tokenizer_dir();
    let model = dir.path().join("model.onnx");
    let refused = || WalkFailure::Refused("cpu: memory budget".into());
    let rows: [(Result<(), &str>, Option<WalkFailure<FactExtractionError>>, Result<f64, WalkFailure<FactExtractionError>>, usize); 3] = [
        (Ok(()), None, Ok(0.7), 1),
        (Err("judge package file hash differs"), None,
            Err(WalkFailure::Failed(FactExtractionError::InvalidRequest("judge package file hash differs".into()))), 0),
        (Ok(()), Some(refused()), Err(refused()), 1),
    ];
    for (verified, open_error, expected, opens) in rows {
        let opened = Arc::new(Mutex::new(Vec::new()));
        let seen = opened.clone();
        let loaded = CrossEncoderJudge::load(&model, &dir.path().join("tokenizer.json"), 512,
            move |path| -> Result<Arc<dyn CrossEncoderScorer>, WalkFailure<FactExtractionError>> {
                seen.lock().unwrap().push(path.to_path_buf());
                match open_error {
                    Some(error) => Err(error),
                    None => Ok(Arc::new(FakeScorer::new(vec![0.7]))),
                }
            },
            move || verified.map_err(|reason| WalkFailure::Failed(FactExtractionError::InvalidRequest(reason.into()))));
        assert_eq!(*opened.lock().unwrap(), vec![model.clone(); opens]);
        let scored = loaded.and_then(|judge| judge.score(&candidate(), "a").map_err(WalkFailure::Failed));
        assert_eq!(scored, expected);
        assert_eq!(opened.lock().unwrap().len(), opens);
    }
}
