// codechi:test zit
use super::*;
use crate::{HostedPlacement, HostedSpanEncoder, ModelComputeUnit, ModelHostError, ModelHostLoaders, ModelLoadState};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Echo;
impl HostedSpanEncoder for Echo {
    fn encode(&self, texts: &[String], _: HostedTextKind) -> Result<Vec<Vec<f32>>, ModelHostError> {
        if texts == ["bad"] { return Err(ModelHostError::Failed("bad input".into())); }
        Ok(texts.iter().map(|t| vec![t.len() as f32]).collect())
    }
    fn hosted_placement(&self) -> Option<HostedPlacement> { Some(HostedPlacement { unit: ModelComputeUnit::NeuralEngine, fallback_reason: None }) }
}

struct Labeller;
impl crate::ModelRuntimeBackend for Labeller {
    fn classify(&mut self, request: &crate::ClassificationRequest, _: &AtomicBool) -> Result<crate::RuntimeClassification, crate::RuntimeFailure> {
        Ok(crate::RuntimeClassification { request_id: request.request_id, scores: vec![], covered_labels: 0, truncated: false })
    }
    fn generate(&mut self, _: &crate::StructuredGenerationRequest, _: &AtomicBool) -> Result<crate::RuntimeGeneration, crate::RuntimeFailure> {
        Err(crate::RuntimeFailure::UnsupportedPackage)
    }
    fn observed_memory(&self, now_millis: i64) -> crate::RuntimeMemorySample {
        crate::RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) {}
}

#[test]
fn nearest_rank_percentiles() {
    assert_eq!(percentile(&[], 0.5), None);
    assert_eq!(percentile(&[4.0, 1.0, 3.0, 2.0], 0.5), Some(2.0));
    assert_eq!(percentile(&(1..=20).map(f64::from).collect::<Vec<_>>(), 0.95), Some(19.0));
    assert_eq!(percentile(&[7.0], 0.95), Some(7.0));
}

#[test]
fn the_classifier_passes_its_judge_template_digest_to_the_load() {
    const DIGEST: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
    let loads: Arc<Mutex<Vec<Option<String>>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded_loads = Arc::clone(&loads);
    let host = ModelHost::new(ModelHostLoaders {
        backends: Some(Box::new(move |_, digest| {
            recorded_loads.lock().unwrap().push(digest.map(str::to_string));
            Ok((Box::new(Labeller), Some(HostedPlacement { unit: ModelComputeUnit::Gpu, fallback_reason: None })))
        })),
        ..Default::default()
    });
    let mut descriptor: crate::ModelPackageDescriptor = serde_json::from_str(r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"a","precision":"fp16","backendABI":"b","adapterVersion":"v","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":1,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}"#).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let request = crate::ClassificationRequest { request_id: uuid::Uuid::nil(), text: "t".into(),
        labels: vec![crate::RuntimeLabel { id: "a".into(), text: "a".into() }], multi_label: false, task_recipe: "r".into(),
        limit: 1, deadline_millis: 0 };
    let base = Instant::now();
    let readings = Mutex::new(0u64);
    let now = || { let mut count = readings.lock().unwrap(); *count += 1; base + Duration::from_millis(10 * *count) };

    let report = classifier(&host, &descriptor, Some(DIGEST), &[request], BenchPlan::repeats(2), &now, &mut || {});

    assert_eq!(*loads.lock().unwrap(), vec![Some(DIGEST.to_string())]);
    assert_eq!(report.failures, 0);
}

#[test]
fn a_run_times_the_load_then_every_item_and_counts_the_failures() {
    let mut loaders = ModelHostLoaders::default();
    loaders.span_encoders.insert("m".into(), Box::new(|_, _| Ok(Arc::new(Echo) as Arc<dyn HostedSpanEncoder>)));
    let host = ModelHost::new(loaders);
    let base = Instant::now();
    let readings = Mutex::new(0u64);
    let now = || { let mut count = readings.lock().unwrap(); *count += 1; base + Duration::from_millis(10 * *count) };
    let texts: Vec<String> = ["a", "bad", "ccc"].map(String::from).to_vec();
    let mut loaded = 0;
    let report = encoder(&host, "m", &texts, BenchPlan::repeats(2), &now, &mut || loaded += 1);
    assert_eq!(loaded, 1);
    assert_eq!((report.kind.as_str(), report.inputs, report.repeats, report.items), ("encoder", 3, 2, 6));
    assert_eq!((report.load_seconds, report.ms_per_item_median, report.ms_per_item_p95), (Some(0.01), Some(10.0), Some(10.0)));
    assert_eq!((report.failures, report.first_failure.as_deref()), (2, Some("bad input")));
    assert_eq!((report.load_state[0].state, report.load_state[0].unit), (ModelLoadState::Running, Some(ModelComputeUnit::NeuralEngine)));
    let absent = encoder(&host, "absent", &texts[..1], BenchPlan::repeats(3), &now, &mut || loaded += 1);
    assert_eq!(loaded, 1, "no load, no sample");
    assert_eq!((absent.load_seconds, absent.items, absent.failures, absent.ms_per_item_median), (None, 0, 1, None));
    let longer = encoder(&host, "m", &texts[..1], BenchPlan { repeats: 1, minimum_seconds: 0.1 }, &now, &mut || {});
    assert!(longer.items > 1 && longer.failures == 0, "{longer:?}");
    let none = encoder(&host, "m", &[], BenchPlan::repeats(3), &now, &mut || {});
    assert_eq!(none.first_failure.as_deref(), Some("no inputs"));
    assert_eq!(none.items, 0);
    struct Scorer;
    impl crate::HostedPairScorer for Scorer {
        fn score(&self, _: &str, passages: &[String]) -> Result<Vec<f32>, ModelHostError> { Ok(vec![1.0; passages.len()]) }
        fn hosted_placement(&self) -> Option<HostedPlacement> { Some(HostedPlacement { unit: ModelComputeUnit::NeuralEngine, fallback_reason: None }) }
    }
    let mut scorers = ModelHostLoaders::default();
    scorers.pair_scorers.insert("s".into(), Box::new(|_, _| Ok(Arc::new(Scorer) as Arc<dyn crate::HostedPairScorer>)));
    let pairs = pair(&ModelHost::new(scorers), "s", &[("q".into(), "p".into())], BenchPlan::repeats(3), &now, &mut || {});
    assert_eq!((pairs.kind.as_str(), pairs.items, pairs.failures), ("pair", 3, 0));
    let backed = ModelHost::new(ModelHostLoaders { backends: Some(Box::new(|_, _| Ok((Box::new(Labeller) as Box<dyn crate::ModelRuntimeBackend>,
        Some(HostedPlacement { unit: ModelComputeUnit::Gpu, fallback_reason: None }))))), ..Default::default() });
    let mut descriptor: crate::ModelPackageDescriptor = serde_json::from_str(r#"{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"a","precision":"fp16","backendABI":"b","adapterVersion":"v","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":1,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}"#).unwrap();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let request = crate::ClassificationRequest { request_id: uuid::Uuid::new_v4(), text: "t".into(),
        labels: vec![crate::RuntimeLabel { id: "a".into(), text: "a".into() }], multi_label: false, task_recipe: "r".into(),
        limit: 1, deadline_millis: 0 };
    let classified = classifier(&backed, &descriptor, None, &[request], BenchPlan::repeats(2), &now, &mut || {});
    assert_eq!((classified.kind.as_str(), classified.model.as_str(), classified.items, classified.failures), ("classifier", descriptor.package_id.as_str(), 2, 0));
    assert_eq!(classified.load_state[0].unit, Some(ModelComputeUnit::Gpu));
    let json = serde_json::to_value(&report).unwrap();
    assert!(json.get("msPerItemP95").is_some() && json.get("loadSeconds").is_some());
    assert_eq!(json["loadState"], serde_json::json!([{"model": "m", "state": "running", "unit": "neural-engine"}]));
}
