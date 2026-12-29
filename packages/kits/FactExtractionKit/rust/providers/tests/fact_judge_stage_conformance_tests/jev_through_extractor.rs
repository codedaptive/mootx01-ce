// codechi:test rit
use fact_extraction_kit::*;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use super::support::{extractor, request};

// ── The Jev judge through the extractor (stub transport; no network) ─────────

/// Answers every request with p(true) `noul`, counting them.
struct ScriptedJev {
    noul: f64,
    calls: AtomicUsize,
}
impl fact_extraction_kit_providers::JevTransport for ScriptedJev {
    fn post(&self, _: &[u8], _: &str)
        -> Result<fact_extraction_kit_providers::jev_fact_judge::JevHttpResponse, fact_extraction_kit_providers::jev_fact_judge::JevJudgeFailure> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(fact_extraction_kit_providers::jev_fact_judge::JevHttpResponse {
            status: 200,
            body: format!(r#"{{"answers":{{"stated":{{"noul":{}}}}}}}"#, self.noul).into_bytes(),
        })
    }
}

/// Always 0.42, on the device.
struct FixedLocal;
impl FactJudge for FixedLocal {
    fn judge(&self, _: &FactJudgeCandidate, _: &str, _: &FactSourceAccess) -> Result<FactJudgment, FactExtractionError> {
        Ok(FactJudgment::Local { confidence: 0.42 })
    }
}

fn jev_over(noul: f64) -> (Arc<dyn FactJudge>, Arc<ScriptedJev>) {
    let transport = Arc::new(ScriptedJev { noul, calls: AtomicUsize::new(0) });
    let judge = fact_extraction_kit_providers::JevFactJudge::new(Some(Arc::new(FixedLocal)),
        fact_extraction_kit_providers::jev_fixed_key(fact_extraction_kit_providers::JevKey::new("fixture-jev-key-NOT-REAL-7f3a9c").unwrap()),
        transport.clone(), None, Arc::new(|| 0));
    (Arc::new(judge), transport)
}

#[test]
fn below_its_jev_cut_a_candidate_is_not_stored_and_at_or_above_it_is_stored_as_jevs() {
    // The vector's templates are age and occupation (the fact group, cut 0.75).
    let mut request = request();
    request.source_access = FactSourceAccess { sensitivity: 0, exportability: 32, provenance_sensitivity: 0, vault_class: false };
    let (below, _) = jev_over(0.5);
    let dropped = extractor(Some(below)).extract_shaped(&request).unwrap();
    assert!(dropped.canonical_candidates.is_empty());
    let suffix = format!(":{}", fact_extraction_kit_providers::selected_tiny_fact_extractor::BELOW_JEV_CUT_REASON);
    assert!(dropped.rejected_reasons.iter().any(|reason| reason.ends_with(&suffix)), "{:?}", dropped.rejected_reasons);
    // The span's below-cut candidates come before its parse refusals, in both ports (the Swift twin
    // asserts the same list).
    assert_eq!(dropped.rejected_reasons, ["age:below_jev_cut", "occupation:below_jev_cut", "age:below_jev_cut",
        "age:ungrounded", "age:below_jev_cut"]);

    let (above, _) = jev_over(0.8);
    let kept = extractor(Some(above)).extract_shaped(&request).unwrap();
    assert!(!kept.canonical_candidates.is_empty());
    assert!(kept.canonical_candidates.iter().all(|c| c.judge_source == FactJudgeSource::Jev && c.candidate.confidence == 0.8));
    let floored = apply_confidence_floor(0.99, &kept);
    assert_eq!(floored.canonical_candidates.len(), kept.canonical_candidates.len(), "a Jev-decided fact passed its cut");
    assert_eq!(floored.response.candidates, kept.response.candidates);

    // The same request from a source that may not leave: the local judge decides, nothing is sent.
    let mut local = request.clone();
    local.source_access = FactSourceAccess::LOCAL_ONLY;
    let (silent_judge, silent) = jev_over(0.99);
    let local_result = extractor(Some(silent_judge)).extract_shaped(&local).unwrap();
    assert!(local_result.canonical_candidates.iter().all(|c| c.judge_source == FactJudgeSource::Local && c.candidate.confidence == 0.42));
    assert_eq!(silent.calls.load(Ordering::SeqCst), 0);
    assert!(apply_confidence_floor(0.99, &local_result).canonical_candidates.is_empty());
}
