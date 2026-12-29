// codechi:test rit
use std::sync::{Arc, Mutex};

use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use fact_extraction_kit_providers::jev_fact_judge::*;

use super::support::*;

#[test]
fn every_failure_class_falls_back_and_no_line_carries_the_key() {
    let server_body = format!("server says {CANNED_KEY}");
    let cases: Vec<(Result<JevHttpResponse, JevJudgeFailure>, JevJudgeFailure)> = vec![
        (Err(JevJudgeFailure::Offline), JevJudgeFailure::Offline),
        (Err(JevJudgeFailure::Timeout), JevJudgeFailure::Timeout),
        (status(429, b""), JevJudgeFailure::RateLimited),
        (status(302, b""), JevJudgeFailure::Redirect),
        (status(500, server_body.as_bytes()), JevJudgeFailure::Status(500)),
        (status(200, &vec![b' '; JEV_MAXIMUM_RESPONSE_BYTES + 1]), JevJudgeFailure::Oversized),
        (status(200, b"not json"), JevJudgeFailure::Malformed),
        (answer("1.5"), JevJudgeFailure::Malformed),
        (answer("true"), JevJudgeFailure::Malformed),
        (status(200, br#"{"answers":{}}"#), JevJudgeFailure::Malformed),
        (Err(JevJudgeFailure::Transport("io Other".into())), JevJudgeFailure::Transport("io Other".into())),
    ];
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    for (reply, expected) in &cases {
        for local in [Some(Arc::new(FixedLocal) as Arc<dyn FactJudge>), None] {
            let seen = Arc::new(Mutex::new(None));
            let (sink, record) = (lines.clone(), seen.clone());
            let log: JevFailureLog = Arc::new(move |failure: &JevJudgeFailure| {
                sink.lock().unwrap().push(failure.to_string());
                *record.lock().unwrap() = Some(failure.clone());
            });
            let stub = StubTransport::new(vec![reply.clone()]);
            let expected_verdict = if local.is_some() { FactJudgment::Local { confidence: 0.42 } } else { FactJudgment::Unjudged };
            let judge = judge_over(local, stub.clone(), Some(log));
            assert_eq!(judge.judge(&candidate(), "Maya plays chess.", &PERMITTED).unwrap(), expected_verdict, "{expected:?}");
            assert_eq!(stub.count(), 1);
            assert_eq!(seen.lock().unwrap().as_ref(), Some(expected));
        }
    }
    let lines = lines.lock().unwrap().clone();
    assert_eq!(lines.len(), cases.len() * 2);
    assert!(lines.contains(&"jev judge: HTTP 500".to_string()));
    assert!(lines.contains(&"jev judge: rate limited".to_string()));
    let key = JevKey::new(CANNED_KEY).unwrap();
    let setup = JevJudgeSetup { key_source: jev_fixed_key(key.clone()), transport: StubTransport::new(vec![]),
                                failure_log: None, clock: Arc::new(|| 0) };
    let everything: Vec<String> = lines.into_iter()
        .chain(cases.iter().map(|(_, failure)| format!("{failure} {failure:?}")))
        .chain([format!("{key:?}"), format!("{setup:?}")])
        .collect();
    assert!(everything.iter().all(|line| !line.contains(CANNED_KEY)));
    assert_eq!(JevKey::new("   "), None);
    assert_eq!(JevKey::new("has space"), None);
    assert_eq!(JevKey::new(&format!(" {CANNED_KEY}\n")).unwrap().value(), CANNED_KEY);
}

/// Counts the releases it is asked for.
struct ReleaseCounting(std::sync::atomic::AtomicUsize);
impl FactJudge for ReleaseCounting {
    fn judge(&self, _: &FactJudgeCandidate, _: &str, _: &FactSourceAccess) -> Result<FactJudgment, FactExtractionError> {
        Ok(FactJudgment::Local { confidence: 0.42 })
    }
    fn release_model(&self) { self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst); }
}

#[test]
fn a_release_reaches_the_local_judge_so_its_model_unloads_between_batches() {
    let local = Arc::new(ReleaseCounting(std::sync::atomic::AtomicUsize::new(0)));
    let judge = judge_over(Some(local.clone()), StubTransport::new(vec![]), None);
    judge.release_model();
    assert_eq!(local.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    // Without a local judge there is nothing to release.
    judge_over(None, StubTransport::new(vec![]), None).release_model();
}

#[test]
fn a_path_failure_pauses_jev_for_a_minute_and_a_batch_end_lifts_it() {
    let now = Arc::new(std::sync::atomic::AtomicI64::new(1_000));
    let clock = { let now = now.clone(); Arc::new(move || now.load(std::sync::atomic::Ordering::SeqCst)) as JevClock };
    let stub = StubTransport::new(vec![Err(JevJudgeFailure::Timeout), answer("0.9"), answer("0.9")]);
    let judge = JevFactJudge::new(Some(Arc::new(FixedLocal)), jev_fixed_key(JevKey::new(CANNED_KEY).unwrap()),
                                  stub.clone(), None, clock);
    let local = FactJudgment::Local { confidence: 0.42 };
    assert_eq!(judge.judge(&candidate(), "Maya plays chess.", &PERMITTED).unwrap(), local);
    // Paused: the next candidates go to the local judge without a request.
    for _ in 0..5 { assert_eq!(judge.judge(&candidate(), "Maya plays chess.", &PERMITTED).unwrap(), local); }
    assert_eq!(stub.count(), 1);
    now.store(1_000 + JEV_PAUSE_MILLIS, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(judge.judge(&candidate(), "Maya plays chess.", &PERMITTED).unwrap(), FactJudgment::Jev { p_true: 0.9, cut: 0.89 });
    assert_eq!(stub.count(), 2);
    // An answer the service gave (a status) does not pause; a batch end lifts a pause at once.
    let stub = StubTransport::new(vec![status(500, b""), Err(JevJudgeFailure::Offline), answer("0.9")]);
    let judge = judge_over(Some(Arc::new(FixedLocal)), stub.clone(), None);
    judge.judge(&candidate(), "x", &PERMITTED).unwrap();
    judge.judge(&candidate(), "x", &PERMITTED).unwrap();
    assert_eq!(stub.count(), 2);
    judge.judge(&candidate(), "x", &PERMITTED).unwrap();
    assert_eq!(stub.count(), 2, "paused after offline");
    judge.release_model();
    assert_eq!(judge.judge(&candidate(), "x", &PERMITTED).unwrap(), FactJudgment::Jev { p_true: 0.9, cut: 0.89 });
    assert_eq!(stub.count(), 3);
}

#[test]
fn a_refused_key_sends_nothing_more_until_the_estate_holds_another_key() {
    let current = Arc::new(Mutex::new(Some(JevKey::new(CANNED_KEY).unwrap())));
    let source: JevKeySource = { let current = current.clone(); Arc::new(move || current.lock().unwrap().clone()) };
    let stub = StubTransport::new(vec![status(401, b""), answer("0.9")]);
    let judge = JevFactJudge::new(Some(Arc::new(FixedLocal)), source, stub.clone(), None, Arc::new(|| 0));
    for _ in 0..4 { judge.judge(&candidate(), "x", &PERMITTED).unwrap(); }
    judge.release_model();
    judge.judge(&candidate(), "x", &PERMITTED).unwrap();
    assert_eq!(stub.count(), 1, "one request with the refused key");
    *current.lock().unwrap() = Some(JevKey::new("fixture-jev-key-NOT-REAL-second").unwrap());
    assert_eq!(judge.judge(&candidate(), "x", &PERMITTED).unwrap(), FactJudgment::Jev { p_true: 0.9, cut: 0.89 });
    assert_eq!(stub.count(), 2);
    // The switch off (no key in force) stops requests at once, without a new judge.
    *current.lock().unwrap() = None;
    assert_eq!(judge.judge(&candidate(), "x", &PERMITTED).unwrap(), FactJudgment::Local { confidence: 0.42 });
    assert_eq!(stub.count(), 2);
    // A 403 refuses the key as a 401 does; another status does not.
    let forbidden = StubTransport::new(vec![status(403, b""), status(500, b""), answer("0.9")]);
    let judge = judge_over(Some(Arc::new(FixedLocal)), forbidden.clone(), None);
    for _ in 0..3 { judge.judge(&candidate(), "x", &PERMITTED).unwrap(); }
    assert_eq!(forbidden.count(), 1);
    assert!(!JevJudgeFailure::Status(500).rejects_key() && JevJudgeFailure::Status(401).rejects_key());
}
