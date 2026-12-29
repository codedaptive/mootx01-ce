// codechi:test rit
use super::*;

/// S-256 item 1: the expunge writes a fence for every covered chunk key of an enabled engine, so
/// the same keys are already fenced afterwards.
/// No Swift twin by name: covered by `initializedEngineFenceExactCoveredUnaffectedAndNewReAddKeys`.
#[test]
fn s256_expunge_fences_the_covered_chunk_keys() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let device = Device::open("s256-fence");
    let _engine = enabled_engine(&device, &relay);
    device.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("ingest S");
    let keys = device.chunk_ids(SOURCE_S);
    assert!(!keys.is_empty(), "S holds a chunk");

    device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge S");
    assert_eq!(
        newly_fenced(&device, "chunks", &keys),
        0,
        "every covered chunk key is already fenced by the expunge (S-256 item 1)"
    );
}

/// guard_: a source the expunge does not cover stays unfenced.
/// No Swift twin by name: covered by `initializedEngineFenceExactCoveredUnaffectedAndNewReAddKeys`.
#[test]
fn guard_unaffected_source_keys_stay_unfenced() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let device = Device::open("s256-guard");
    let _engine = enabled_engine(&device, &relay);
    device.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("ingest S");
    device.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("ingest T");
    device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge S");

    let keys_t = device.chunk_ids(SOURCE_T);
    assert_eq!(newly_fenced(&device, "chunks", &keys_t), keys_t.len(), "T's keys were never fenced");
}
