// codechi:test rit
use super::*;

/// O2 (§ 14): `expunge` drops the queued `_fed_outbox` payloads of every chunk of the source it
/// erases, inside its transaction, so no queued chunk entry of S can push S's text after the
/// erasure. T's chunk entries and the queued `corpus_erasures` entry stay queued.
///
/// The outbox is populated through the public engine route: `FederationSyncEngine::enable`
/// migrates the Federation side schema on the device's estate, `enqueue` queues one `chunks`
/// record per chunk of S and T carrying the full row (text included) and one `corpus_erasures`
/// record for S, and `disable` stops the engine, keeping the durable outbox. The device ingests
/// before `enable`, so the observer queues nothing of its own.
#[test]
fn o2_expunge_drops_the_sources_queued_chunk_payloads() {
    use convergence_kit::{
        FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine, SyncEventKind, SyncRecord, SyncValueMap,
    };

    let _guard = shared_lock();
    let a = Device::open("o2");
    a.corpus.ingest(&multi_chunk_text("s"), SOURCE_S, T_INGEST).expect("A ingests S");
    a.corpus.ingest(&multi_chunk_text("t"), SOURCE_T, T_INGEST).expect("A ingests T");
    let s_rows = a.chunk_rows(SOURCE_S);
    let t_rows = a.chunk_rows(SOURCE_T);
    assert!(s_rows.len() >= 2 && t_rows.len() >= 2, "S and T must each chunk into several chunks");

    let mut engine =
        FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
    let manifest = corpus_kit::CorpusKitSync::manifest("o2-zone");
    let schema_version = manifest.schema_version;
    let kit_id = manifest.kit_id.clone();
    corpus_kit::CorpusKitSync::enable(&mut engine, corpus_kit::CorpusSyncEngineKind::Federation, manifest, Arc::clone(&a.storage))
        .expect("enable the federation engine on A");
    let queue = |engine: &mut FederationSyncEngine, table: &str, row: &BTreeMap<String, TypedValue>| {
        let record = SyncRecord::new(
            table,
            SyncEventKind::Insert,
            row_id(row),
            Some(SyncValueMap::from_typed(row.clone())),
            row_stamp(row),
            schema_version,
            kit_id.as_str(),
        );
        engine.enqueue(record).unwrap_or_else(|e| panic!("enqueue a {table} record: {e:?}"));
    };
    for row in s_rows.iter().chain(t_rows.iter()) {
        assert!(!row_text(row).is_empty(), "a queued chunk payload carries its text");
        queue(&mut engine, "chunks", row);
    }
    let erasure_key = erasure_uuid(SOURCE_S, hlc(T_EXPUNGE, 0, 1));
    queue(&mut engine, "corpus_erasures", &c_origin_erasure(SOURCE_S, hlc(T_EXPUNGE, 0, 1)));
    engine.disable().expect("disable the federation engine");

    let chunk_key = |row: &BTreeMap<String, TypedValue>| ("chunks".to_string(), row_id(row).to_string());
    let before = fed_outbox_keys(&a);
    for row in s_rows.iter().chain(t_rows.iter()) {
        assert!(before.contains(&chunk_key(row)), "chunk {} is queued before the expunge", row_id(row));
    }

    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S with S's chunks queued outbound");

    let after = fed_outbox_keys(&a);
    let s_left: Vec<Uuid> = s_rows.iter().filter(|row| after.contains(&chunk_key(row))).map(row_id).collect();
    assert!(s_left.is_empty(), "queued chunk payloads of S survive the expunge: {s_left:?}");
    for row in &t_rows {
        assert!(after.contains(&chunk_key(row)), "T's queued chunk {} was dropped", row_id(row));
    }
    assert!(
        after.contains(&("corpus_erasures".to_string(), erasure_key.to_string())),
        "the queued corpus_erasures entry of S was dropped"
    );
    assert_scrubbed(&a.chunk_rows(SOURCE_S), "O2 A after expunge");
}

/// G10: `corpus_erasures` is an attached-excluded table, and the attached profile declares no
/// such table.
#[test]
fn g10_attached_profile_excludes_erasures() {
    assert!(corpus_kit::attached_excluded_tables().contains("corpus_erasures"));
    let components = corpus_kit::attached_component_declarations();
    assert!(components.iter().flat_map(|d| &d.tables).all(|t| t.name != "corpus_erasures"));
}
