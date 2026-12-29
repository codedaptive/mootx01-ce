// codechi:test zit
use super::*;
use super::test_support::*;

/// After fold-in through Estate, without reopening, room and wing coverage holds every bit of the committed v2.
#[test]
fn fold_in_coverage_holds_v2_bits_without_reopen() {
    run_backends(|sqlite| {
        let _lock = telemetry_lock();
        let e = estate_fixture(sqlite);
        let constituents: Vec<Drawer> = (0..3).map(|i| captured(&e.estate, &format!("constituent {i}"))).collect();
        let parent = constituents[0].parent_node_id.clone();
        let mut prior = Drawer::new(Uuid::new_v4().to_string(), "prior vague", parent.as_str(),
            "fold-in-actor", NOW, "test-model-v1");
        prior.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        e.store.add_drawer(&prior, NOW).unwrap();
        set_state(&*e.base, &prior, State::Active);
        let mut v2 = Drawer::new(Uuid::new_v4().to_string(), "enlarged vague", parent.as_str(),
            "fold-in-actor", NOW, "test-model-v1");
        v2.lineage_id = prior.lineage_id;
        v2.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        v2.adjective_bitmap |= 32 << 6;
        v2.provenance = 1 << 3;
        let sink = Arc::new(CapturingSink::new());
        let estate_tag = e.store.read_manifest().unwrap().estate_uuid;
        let _scope = TelemetryScope::install(sink.clone());
        let before = sink.capture_emissions(&estate_tag);
        let ids: Vec<&str> = constituents.iter().map(|d| d.id.as_str()).collect();
        let result = e.estate.fold_in_transactionally(&v2, &prior.id, &ids, "fold-caller", NOW + 1_000);
        let emitted = sink.capture_emissions(&estate_tag) - before;
        let committed = e.store.get_drawer(&v2.id).unwrap().expect("committed v2 must exist");
        let gaps = coverage_gaps(&*e.store, &committed);
        assert!(result.is_ok() && gaps.is_empty() && emitted == 1,
            "fold-in coverage parity: result={result:?}, coverage_gaps={gaps:?}, capture_emissions={emitted} (want 1)");
    });
}

/// After consolidation through Estate, without reopening, room and wing coverage holds every bit of the committed vague drawer.
#[test]
fn consolidation_coverage_holds_vague_bits_without_reopen() {
    run_backends(|sqlite| {
        let _lock = telemetry_lock();
        let e = estate_fixture(sqlite);
        let constituents: Vec<Drawer> = (0..3).map(|i| captured(&e.estate, &format!("constituent {i}"))).collect();
        let mut vague = Drawer::new(Uuid::new_v4().to_string(), "consolidated vague",
            constituents[0].parent_node_id.as_str(), "fold-in-actor", NOW, "test-model-v1");
        vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        vague.adjective_bitmap |= 32 << 6;
        vague.provenance = 1 << 3;
        let sink = Arc::new(CapturingSink::new());
        let estate_tag = e.store.read_manifest().unwrap().estate_uuid;
        let _scope = TelemetryScope::install(sink.clone());
        let before = sink.capture_emissions(&estate_tag);
        let ids: Vec<&str> = constituents.iter().map(|d| d.id.as_str()).collect();
        let result = e.estate.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
        let emitted = sink.capture_emissions(&estate_tag) - before;
        let committed = e.store.get_drawer(&vague.id).unwrap().expect("committed vague drawer must exist");
        let gaps = coverage_gaps(&*e.store, &committed);
        assert!(result.is_ok() && gaps.is_empty() && emitted == 1,
            "consolidation coverage parity: result={result:?}, coverage_gaps={gaps:?}, capture_emissions={emitted} (want 1)");
    });
}

/// A capture whose coverage fails after its source commit keeps the commit and counts one emission.
#[test]
fn capture_telemetry_reports_committed_capture_when_coverage_fails() {
    run_backends(|sqlite| {
        let _lock = telemetry_lock();
        let sink = Arc::new(CapturingSink::new());
        let _scope = TelemetryScope::install(sink.clone());
        let mut violations = plain_capture_coverage_refusal(sqlite, &sink);
        violations.extend(consolidation_coverage_refusal(sqlite, &sink));
        violations.extend(fold_in_coverage_refusal(sqlite, &sink));
        assert!(violations.is_empty(), "coverage failure after commit: {}", violations.join("; "));
    });
}
