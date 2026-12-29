// codechi:test zit
use super::*;

// ── Retrain progress ──────────────────────────────────────────────────────

/// A retrain over six documents in re-embed chunks of five (the chunk size is
/// shrunk from its 20,000 default so the estate spans two chunks) reports: training
/// once at 0, re-embedding at 5 and 6, publishing at 6 — and
/// nothing more often than once per batch.
#[test]
fn reindex_reports_progress_once_per_batch() {
    use corpus_kit::{CorpusRetrainingProgress, RetrainingPhase};
    let (storage, _guard) = make_scratch_storage();
    let source = FaultSource::new();
    // Six records cross the 5-record batch boundary with one final partial batch.
    for index in 1..=6 { source.put(&format!("progress-{index}"), &format!("progress corpus row {index}")); }
    let engine = make_ri_engine(storage.clone(), source.clone());
    engine.set_reembed_chunk_size(5);
    let seen: std::sync::Mutex<Vec<CorpusRetrainingProgress>> = std::sync::Mutex::new(Vec::new());
    let report = engine
        .reindex_with_budget_reporting(NOW_MILLIS, &RetrainingBudget::unbounded(), &|p| {
            seen.lock().unwrap().push(p.clone());
        })
        .expect("reporting reindex");
    assert_eq!(report.completed_model_ids, vec![RI_MODEL_ID.to_string()]);
    let seen = seen.into_inner().unwrap();
    let shape: Vec<(RetrainingPhase, usize, usize)> =
        seen.iter().map(|p| (p.phase, p.done, p.total)).collect();
    assert_eq!(shape, vec![
        (RetrainingPhase::Training, 0, 6),
        (RetrainingPhase::ReEmbedding, 5, 6),
        (RetrainingPhase::ReEmbedding, 6, 6),
        (RetrainingPhase::Publishing, 6, 6),
    ]);
    assert!(seen.iter().all(|p| p.model_id == RI_MODEL_ID));
    assert_eq!(RetrainingPhase::ReEmbedding.as_str(), "re-embedding");
}

/// `basis_retrain_owed` is a read the drain finisher asks: true before any
/// training, false once the bases are trained on the indexed corpus, true
/// again when the corpus has grown past the gate (max(25, 10%)) since. Sixty
/// documents keep the basis past the young-basis settle threshold so the
/// growth is not retrained inline by `index_content`.
#[test]
fn basis_retrain_owed_tracks_training_and_growth() {
    let (storage, _guard) = make_scratch_storage();
    let source = FaultSource::new();
    for index in 1..=60 { source.put(&format!("owed-{index}"), &format!("owed corpus row {index} alpha beta")); }
    let engine = make_ri_engine(storage.clone(), source.clone());
    assert!(engine.basis_retrain_owed().expect("owed read"), "untrained: owed");
    engine.reindex(NOW_MILLIS).expect("initial reindex");
    assert!(!engine.basis_retrain_owed().expect("owed read"), "trained on the indexed corpus: not owed");
    for index in 61..=84 {
        let id = format!("owed-{index}");
        source.put(&id, &format!("owed corpus row {index} gamma delta"));
        engine.index_content(&id, NOW_MILLIS + index as i64).expect("index");
    }
    assert!(!engine.basis_retrain_owed().expect("owed read"), "24 new documents: under the floor of 25");
    let id = "owed-85".to_string();
    source.put(&id, "owed corpus row 85 epsilon");
    engine.index_content(&id, NOW_MILLIS + 85).expect("index");
    assert!(engine.basis_retrain_owed().expect("owed read"), "25 new documents: owed");
}
