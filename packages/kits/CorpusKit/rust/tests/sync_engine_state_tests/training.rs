// codechi:test zit
use super::*;

/// S-251 training: once its erasure is held, a trainable model trains and embeds exactly its live
/// inputs on both held models. The covered row is scrubbed to "", and training skips that row: the
/// trace holds neither the covered text nor an empty text. The live inputs are observed exactly:
/// T alone after the erasure, and T with the later live U after the later ingest.
#[test]
fn s251_train_never_embeds_a_covered_chunk() {
    let _guard = shared_lock();
    let estate = Estate::open("s251-train");
    let trace: Trace = Arc::new(Mutex::new(Vec::new()));
    let corpus = open_two_held_models(&estate.storage, &trace);
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    corpus.ingest(TEXT_T, SOURCE_T, T_INGEST).expect("ingest T");
    corpus.reindex(T_REINDEX).expect("reindex before the erasure");
    assert!(
        trace_pairs(&trace).contains(&(MODEL_RI.to_string(), TEXT_S.to_string())),
        "precondition: training observes S before the erasure"
    );

    hold_erasure_of(&estate.storage, SOURCE_S, "s251-train-elsewhere", T_EXPUNGE);
    reset_trace(&trace);
    corpus.reindex(T_REINDEX + 1).expect("reindex with the erasure held");
    assert_eq!(
        trace_pairs(&trace),
        expected_pairs(&[(MODEL_RI, TEXT_T), (MODEL_LSA, TEXT_T)]),
        "training sees exactly the live text T on both models: no covered text and no scrubbed empty row"
    );

    reset_trace(&trace);
    corpus.ingest(TEXT_LIVE, SOURCE_U, T_LATER).expect("ingest a live source");
    corpus.reindex(T_LATER + 1).expect("reindex with a live source");
    assert_eq!(
        trace_pairs(&trace),
        expected_pairs(&[
            (MODEL_RI, TEXT_T),
            (MODEL_RI, TEXT_LIVE),
            (MODEL_LSA, TEXT_T),
            (MODEL_LSA, TEXT_LIVE),
        ]),
        "training sees exactly the live inputs T and U on both models"
    );
}
