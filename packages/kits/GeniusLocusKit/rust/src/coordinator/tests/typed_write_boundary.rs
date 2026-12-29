// codechi:test rit
//! The typed write boundary: capture, settle, the fixed FDC key and handle refusals.
use super::*;
use super::support::*;

#[test]
fn typed_write_boundary_captures_settles_and_stamps_fixed_fdc_key() {
    use locus_kit::dataset_handle::DatasetColumnSummary;
    use locus_kit::tunnel_review_ledger::TunnelReviewLedger;
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};

    let (coord, handle) = open_one();
    let mut accept_frame = tunnel_frame("source", "target", "accept");
    accept_frame.kind = TunnelKind::Contradicts;
    accept_frame.origin_class = TunnelOriginClass::Derived;
    accept_frame.lifecycle = TunnelLifecycle::Proposed;
    let accepted = coord
        .capture_tunnel(&handle, accept_frame, NOW)
        .expect("typed capture accept");

    let mut reject_frame = tunnel_frame("source", "target", "reject");
    reject_frame.kind = TunnelKind::Contradicts;
    reject_frame.origin_class = TunnelOriginClass::Derived;
    reject_frame.lifecycle = TunnelLifecycle::Proposed;
    let rejected = coord
        .capture_tunnel(&handle, reject_frame, NOW)
        .expect("typed capture reject");

    coord
        .settle_tunnel(&handle, &accepted.id, true, "accept-reviewer", Some("approved"), NOW + 1)
        .expect("typed accept");
    coord
        .settle_tunnel(&handle, &rejected.id, false, "reject-reviewer", Some("declined"), NOW + 1)
        .expect("typed reject");
    let estate = coord.estate_for(&handle).expect("estate");
    let accepted_after = estate.get_tunnel(&accepted.id).unwrap().unwrap();
    let rejected_after = estate.get_tunnel(&rejected.id).unwrap().unwrap();
    assert_eq!(accepted_after.lifecycle(), TunnelLifecycle::Active);
    assert_eq!(rejected_after.lifecycle(), TunnelLifecycle::Withdrawn);
    // Tunnels have no row-audit event. reviewed_by is the canonical
    // ledger record of the lifecycle reviewer, atomically written with
    // the lifecycle bitmap by the established substrate verb.
    assert_eq!(accepted_after.ext.as_deref(), Some("{\"reviewedBy\":\"accept-reviewer\"}"));
    assert_eq!(rejected_after.ext.as_deref(), Some("{\"reviewedBy\":\"reject-reviewer\"}"));
    assert_eq!(
        TunnelReviewLedger::parse(accepted_after.ext.as_deref()).unwrap().reviewed_by.as_deref(),
        Some("accept-reviewer")
    );
    assert_eq!(
        TunnelReviewLedger::parse(rejected_after.ext.as_deref()).unwrap().reviewed_by.as_deref(),
        Some("reject-reviewer")
    );

    let dataset = coord
        .capture_dataset_handle(
            &handle,
            Uuid::new_v4(),
            vec![DatasetColumnSummary { name: "name".to_string(), data_type: "TEXT".to_string() }],
            0,
            "typed boundary test",
            None,
            "datasets",
            "agent",
            0,
            "004",
            NOW,
        )
        .expect("typed dataset capture");
    assert_eq!(dataset.content_kind(), ContentKind::Dataset);
    assert_eq!(dataset.udc_code, "004");
    assert!(dataset.udc_facets.is_none());
    assert!(dataset.wikidata_qid.is_none());
    assert!(dataset.wikidata_qids_secondary.is_none(),
        "the typed dataset seam is UDC-only until LocusKit gains typed dataset facet/QID slots");

    coord
        .stamp_fdc_recalculation_floor(&handle, "fdc-v4-test")
        .expect("fixed-key floor stamp");
    assert_eq!(estate.meta("aria.fdc.recalced_data_version").unwrap().as_deref(), Some("fdc-v4-test"));

    // Later than every stamp drawn above (NOW, NOW + 1), so the store's HLC
    // takes this instant as is and the audit event's physical time shows it.
    let reanchor_now = NOW + 1_000;
    coord
        .reanchor_anchor_at(
            &handle,
            &dataset.id,
            LatticeAnchor {
                udc_code: "005".to_string(),
                udc_facets: Some("005,005.1".to_string()),
                wikidata_qid: Some("Q4".to_string()),
                wikidata_qids_secondary: Some("Q5,Q6".to_string()),
            },
            "anchor-reviewer",
            "typed anchor correction",
            reanchor_now,
        )
        .expect("typed reanchor");
    let reanchored = estate.get_drawer(&dataset.id).unwrap().unwrap();
    assert_eq!(reanchored.udc_code, "005");
    assert_eq!(reanchored.udc_facets.as_deref(), Some("005,005.1"));
    assert_eq!(reanchored.wikidata_qid.as_deref(), Some("Q4"));
    assert_eq!(reanchored.wikidata_qids_secondary.as_deref(), Some("Q5,Q6"));
    let reanchor_event = estate.audit_trail(&dataset.id).unwrap().pop().unwrap();
    assert_eq!(reanchor_event.actor, "anchor-reviewer");
    assert_eq!(reanchor_event.reason.as_deref(), Some("typed anchor correction"));
    // The caller's instant reaches the audit HLC unchanged, in epoch
    // milliseconds: NOW + 1_000 written out, so a unit slip fails here.
    assert_eq!(reanchor_event.hlc.physical_time, 1_700_000_001_000);
}

#[test]
fn typed_write_boundary_rejects_quiesced_and_stale_handles() {
    let (mut coord, handle) = open_one();
    coord.quiesce(&handle).expect("quiesce");
    let err = coord
        .capture_tunnel(&handle, tunnel_frame("source", "target", "blocked"), NOW)
        .expect_err("quiesced capture must fail");
    assert!(matches!(err, VerbDispatchError::EstateQuiesced { .. }));

    let (mut coord, handle) = open_one();
    coord.close(&handle).expect("close");
    let err = coord
        .stamp_fdc_recalculation_floor(&handle, "stale")
        .expect_err("stale stamp must fail");
    assert!(matches!(err, VerbDispatchError::EstateNotOpen { .. }));

    // The fact-extraction gate answers a quiesced estate, but the batches it
    // guards write, so they refuse one. The row is enabled and the extractor
    // activated before quiescing, so only the quiesce can stop the batch.
    let (mut coord, handle) = open_one();
    coord.permit_fact_extraction_for_testing(&handle, NOW).expect("permit");
    let extractor = WindowExtractor(fact_extraction_kit::FactExtractorModelSpec {
        provider_id: "fixture".into(), model_id: "fixture".into(), model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(), extractor_kind: fact_extraction_kit::FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16000, maximum_facts_per_source: 8,
    });
    coord.activate_fact_extractor(Arc::new(extractor), "recipe", &handle).expect("activate");
    coord.quiesce(&handle).expect("quiesce");
    let err = coord.prepare_fact_extraction_batch(&handle, 16, NOW).err().expect("quiesced fact batch must fail");
    assert_eq!(err, GeniusLocusKitError::EstateQuiesced { estate_uuid: handle.estate_uuid });
    let err = coord.prepare_provider_upgrade_batch(&handle, "lattice-score", 16, NOW).expect_err("quiesced upgrade batch must fail");
    assert!(err.contains("is quiesced and not accepting new work"), "upgrade batch error: {err}");

    // With no row the gate refuses first, so a quiesced estate gets no batch,
    // not a refusal (GENIUSLOCUSKIT_SPEC § FACT_EXTRACTION_DUTY, The gate (off by default)).
    let (mut coord, handle) = open_one();
    let extractor = WindowExtractor(fact_extraction_kit::FactExtractorModelSpec {
        provider_id: "fixture".into(), model_id: "fixture".into(), model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(), extractor_kind: fact_extraction_kit::FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16000, maximum_facts_per_source: 8,
    });
    coord.activate_fact_extractor(Arc::new(extractor), "recipe", &handle).expect("activate");
    coord.quiesce(&handle).expect("quiesce");
    let got = coord.prepare_fact_extraction_batch(&handle, 16, NOW);
    assert!(matches!(got, Ok(None)), "gate-refused quiesced batch: {:?}", got.map(|work| work.is_some()));
}

#[test]
fn compute_dataset_signatures_at_stamps_the_container_fingerprint_with_the_callers_instant() {
    use locus_kit::dataset_handle::DatasetColumnSummary;
    use persistence_kit::types::TypedValue;

    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open_with_federation(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100, true)
        .expect("open");
    let columns = vec![DatasetColumnSummary { name: "name".to_string(), data_type: "TEXT".to_string() }];
    let dataset = coord
        .capture_dataset_handle(
            &handle, Uuid::new_v4(), columns.clone(), 0, "signature stamp test",
            Some("dataset wing"), "dataset room", "agent", 0, "004", NOW,
        )
        .expect("dataset capture");

    // NOW + 5_000: neither the capture's stamp nor a wall-clock read.
    coord
        .compute_dataset_signatures_at(&handle, &dataset.id, &columns, &HashMap::new(), &[], 1_700_000_005_000)
        .expect("signatures");

    let rows = store.storage().expect("storage").row_store()
        .query("container_fingerprints", None, &[], None, None)
        .expect("fingerprint rows");
    let room = rows.iter().find(|row| {
        row.get("wing") == Some(&TypedValue::Text("dataset wing".to_string()))
            && row.get("room") == Some(&TypedValue::Text("dataset room".to_string()))
    }).expect("the dataset room's fingerprint row");
    assert_eq!(room.get("updatedAt"), Some(&TypedValue::Timestamp(1_700_000_005_000)));
}

// The fact-extraction reads answer a quiesced estate as Swift's do; the Rust
// batches they guard refuse it (typed_write_boundary_rejects_quiesced_and_stale_handles).
// Each row: whether the fact-extraction row is written enabled before
// quiescing, and the eligibility report. With no row the gate reports
// Disabled/"featureDisabled"; with the row enabled, no preferred-worker
// configuration and no input provider, a background batch is
// Runnable/"legacyHostAdmission" with the 32-source batch limit.
#[test]
fn fact_extraction_reads_answer_on_a_quiesced_estate() {
    use crate::local_execution_eligibility::{DutyEligibility, LocalExecutionReport, LocalExecutionRequest};

    let rows = [
        ("no row", false, LocalExecutionReport { eligibility: DutyEligibility::Disabled, reason: "featureDisabled", maximum_sources: 0 }),
        ("row enabled", true, LocalExecutionReport { eligibility: DutyEligibility::Runnable, reason: "legacyHostAdmission", maximum_sources: 32 }),
    ];
    for (row, permit, expected_report) in rows {
        let (mut coord, handle) = open_one();
        if permit {
            coord.permit_fact_extraction_for_testing(&handle, NOW).expect("permit");
        }
        coord.quiesce(&handle).expect("quiesce");
        let report = coord
            .local_execution_eligibility(&handle, "fact-extraction", LocalExecutionRequest::BackgroundBatch)
            .unwrap_or_else(|e| panic!("{row}: eligibility on a quiesced estate: {e:?}"));
        assert_eq!(report, expected_report, "{row}: eligibility");
    }
}
