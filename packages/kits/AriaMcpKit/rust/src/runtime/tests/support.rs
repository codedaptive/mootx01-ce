use std::collections::VecDeque;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactAssertionKind, FactCandidate, FactExtractorKind, FactExtractorModelSpec,
};
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};
use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};

use crate::estate_registry::{EstateOpening, EstateRegistry};
use crate::runtime::*;

const NOW: i64 = 1_700_000_000_000;

pub(super) fn split(mut fact: serde_json::Value) -> (serde_json::Value, FactChainPreferences) {
    use genius_locus_kit::estate_preference_table::EstatePreferenceRow;
    let mut preferences = FactChainPreferences::default();
    if let Some(object) = fact.as_object_mut() {
        for (key, row) in [("judge", EstatePreferenceRow::FactJudge), ("threshold_mode", EstatePreferenceRow::FactThresholdMode),
                           ("extractor_unit", EstatePreferenceRow::FactExtractorUnit)] {
            if let Some(value) = object.remove(key) {
                preferences.rows.insert(row, value.as_str().map(str::to_string).unwrap_or_else(|| value.to_string()));
            }
        }
    }
    (fact, preferences)
}

struct ScriptedExtractor {
    spec: FactExtractorModelSpec,
    clock: Arc<AtomicI64>,
    steps: Mutex<VecDeque<(i64, bool)>>,
    candidates: Vec<FactCandidate>,
}

impl FactExtractor for ScriptedExtractor {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.spec
    }

    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        let (elapsed_ms, success) = self.steps.lock().unwrap().pop_front().expect("script exhausted");
        self.clock.fetch_add(elapsed_ms, Ordering::SeqCst);
        if !success {
            return Err(FactExtractionError::InferenceFailed("scripted failure".into()));
        }
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(),
            candidates: self.candidates.clone(),
        })
    }
}

pub(super) fn run_script_with(
    steps: &[(i64, bool)], jumps: &[(usize, i64)], sources: usize,
    candidate: bool, batch: Option<usize>, seed_retry: bool,
) -> (Result<i64, FactExtractionCycleError>, Vec<Duration>, Arc<Mutex<genius_locus_kit::EstateCoordinator>>, genius_locus_kit::EstateHandle, usize) {
    let candidates = if candidate { vec![FactCandidate {
        source_attribution_proof: None, subject: "alpha".into(), predicate: "owns".into(),
        object: "red kayak".into(), evidence_quote: "alpha owns a red kayak".into(),
        confidence: 1.0, assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![],
    }] } else { vec![] };
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    let (coord, handle) = (registry.coord, registry.default.handle);
    let frames = (0..sources).map(|_| CaptureFrame::new(
        "alpha owns a red kayak", CaptureChannel::Typed, "fec-room",
        LatticeAnchor::new("362.4", None, None, None), "fec-tests", "minilm-v6",
    )).collect();
    let source_id = {
        let mut guard = coord.lock().unwrap();
        let seeded = guard.capture_batch(&handle, frames, NOW).expect("seed drawers");
        assert_eq!(seeded.len(), sources);
        assert!(seeded.iter().all(|drawer| drawer.is_fact_extraction_source()));
        if let Some(batch) = batch {
            let mut limits = guard.duty_limits(&handle);
            limits.fact_extraction_batch = batch;
            guard.configure_duty_limits(&handle, limits);
        }
        guard.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0)
            .expect("provision On");
        guard.permit_fact_extraction_for_testing(&handle, NOW).expect("open permit");
        seeded[0].id.clone()
    };
    let now = Arc::new(AtomicI64::new(NOW));
    let sleeps = Arc::new(Mutex::new(Vec::new()));
    let jumps = jumps.to_vec();
    let reads = Arc::new(AtomicUsize::new(0));
    let clock = CycleClock {
        now_ms: {
            let now = Arc::clone(&now);
            let reads = Arc::clone(&reads);
            Arc::new(move || {
                let read = reads.fetch_add(1, Ordering::SeqCst) + 1;
                for &(_, advance) in jumps.iter().filter(|(number, _)| *number == read) {
                    now.fetch_add(advance, Ordering::SeqCst);
                }
                now.load(Ordering::SeqCst)
            })
        },
        sleep: {
            let now = Arc::clone(&now);
            let sleeps = Arc::clone(&sleeps);
            Arc::new(move |duration: Duration| {
                sleeps.lock().unwrap().push(duration);
                now.fetch_add(i64::try_from(duration.as_millis()).unwrap(), Ordering::SeqCst);
            })
        },
    };
    let extractor: Arc<dyn FactExtractor> = Arc::new(ScriptedExtractor {
        spec: FactExtractorModelSpec {
            provider_id: "stub-provider".into(),
            model_id: "stub-model".into(),
            model_version: "stub-v1".into(),
            schema_version: "kgfact-extraction-v1".into(),
            extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 4096,
            maximum_facts_per_source: 8,
        },
        clock: Arc::clone(&now),
        steps: Mutex::new(steps.iter().copied().collect()),
        candidates,
    });
    if seed_retry {
        let mut guard = coord.lock().unwrap();
        guard.activate_fact_extractor(Arc::clone(&extractor), "stub-provider:stub-model:stub-v1", &handle).unwrap();
        let attempts: &[i64] = if batch == Some(0) { &[0, 31_000, 92_000] } else { &[0] };
        for &offset in attempts {
            let work = guard.prepare_fact_extraction_for_source_ids(&handle, &[source_id.clone()], NOW + offset).unwrap().unwrap();
            assert_eq!(work.run().unwrap().failed_sources, 1);
            now.store(NOW + offset, Ordering::SeqCst);
        }
    }
    let result = extraction_cycle(extractor, &coord, handle, true, clock).expect("cycle available")();
    let recorded = sleeps.lock().unwrap().clone();
    (result, recorded, coord, handle, reads.load(Ordering::SeqCst))
}
