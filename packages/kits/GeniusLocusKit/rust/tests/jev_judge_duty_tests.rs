// codechi:test rit
//! The Jev judge's seam in the real fact duty: each
//! source's request carries its drawer's posture (adjective sensitivity and
//! exportability, capture-time sensitivity, vault-class bit 30), and a candidate the
//! extractor reports as Jev-decided is stored with KGFact bit 16 and its
//! confidence band, a local one without. An unmarked public drawer that matches
//! the vault-import rule (ruling R1 A) never reaches the Jev stub either: one
//! imported before the upgrade step ran, a row synced from an older peer
//! (through LocusKit's inbound seam, which marks it, and through a path without
//! it, as every Rust sync path is today) and a PostgreSQL-shaped row (bitmaps
//! read back as `Int`). The bit-level mapping is the
//! `source_access` unit test in `fact_qualification_workflow.rs`. Swift twin:
//! JevJudgeDutyTests.swift.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use fact_extraction_kit::*;
use genius_locus_kit::{EstateCoordinator, EstateHandle, derivations::DerivationStore};
use locus_kit::adjectives::AdjectiveExportability;
use locus_kit::drawer_operational::{CaptureChannel, DrawerFeatureFlags};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact_operational::KGConfidenceBand;
use locus_kit::provenance::Sensitivity;
use persistence_kit::{Column, StoragePredicate, Storage, TypedValue};

const NOW: i64 = 1_700_000_000_000;

fn open() -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("jev-duty"), 0, 100).unwrap();
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    (coordinator, handle, store)
}

fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle, text: &str, exportability: AdjectiveExportability,
           provenance_sensitivity: Sensitivity) -> String {
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"), "test", "test-v1");
    frame.exportability = exportability;
    frame.provenance_sensitivity = provenance_sensitivity;
    coordinator.capture(handle, frame, NOW).unwrap().id
}

#[test]
fn each_source_carries_its_posture_and_a_jev_decided_fact_is_stored_with_bit_16() {
    let (mut coordinator, handle, store) = open();
    let open_id = capture(&coordinator, &handle, "Zoë's birthday is June 20.", AdjectiveExportability::Public, Sensitivity::Normal);
    let closed_id = capture(&coordinator, &handle, "Ada's birthday is June 20.", AdjectiveExportability::Private, Sensitivity::Normal);
    let relabelled_id = capture(&coordinator, &handle, "Bo's birthday is June 20.", AdjectiveExportability::Public, Sensitivity::Secret);
    // A public drawer as vault import captures it (channel ImportedFile, bit 30)
    // never reaches the Jev stub; a typed one carrying only bit 18, the reserved
    // locked zone, is not vault-class and may.
    let flagged_on = |text: &str, flags: i64, channel: CaptureChannel| {
        let mut frame = CaptureFrame::new(text, channel, "facts", LatticeAnchor::udc("000"), "vault-author", "test-v1");
        frame.exportability = AdjectiveExportability::Public;
        frame.feature_flags = flags;
        coordinator.capture(&handle, frame, NOW).unwrap().id
    };
    let flagged = |text: &str, flags: i64| flagged_on(text, flags, CaptureChannel::ImportedFile);
    let vault_id = flagged("Cy's birthday is June 20.", DrawerFeatureFlags::IS_VAULT_CLASS);
    let locked_id = flagged_on("Di's birthday is June 20.", DrawerFeatureFlags::IS_LOCKED_ZONE, CaptureChannel::Typed);
    // Unmarked public drawers that match the vault-import rule (channel
    // ImportedFile, actor not the JSON or palace importer), ruling R1 A.
    // Imported before the mark, as an estate the upgrade step has not reached
    // holds it:
    let pre_upgrade_id = flagged("Ed's birthday is June 20.", 0);
    // Synced from an older peer: the peer's row says vault import and has no
    // bit 30. Through the inbound seam, and through a path without it.
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    let imported = CaptureChannel::ImportedFile.raw_value();
    let stored_bitmap = |id: &str| store.get_drawer(id).unwrap().expect("the drawer").operational_bitmap;
    let peer_row = |id: &str, bitmap: TypedValue| BTreeMap::from([
        ("id".to_string(), TypedValue::Text(id.to_string())),
        ("addedBy".to_string(), TypedValue::Text("vault-author".into())),
        ("operationalBitmap".to_string(), bitmap)]);
    let synced_seam_id = capture(&coordinator, &handle, "Fay's birthday is June 20.", AdjectiveExportability::Public, Sensitivity::Normal);
    locus_kit::inbound_sync::InboundSyncStorage::new(Arc::clone(&storage), Arc::new(|| NOW)).row_store().upsert_sync("drawers",
        peer_row(&synced_seam_id, TypedValue::Bitmap(stored_bitmap(&synced_seam_id) & !0x3F | imported)), &["id".into()]).unwrap();
    let synced_raw_id = capture(&coordinator, &handle, "Gus's birthday is June 20.", AdjectiveExportability::Public, Sensitivity::Normal);
    storage.row_store().upsert_sync("drawers",
        peer_row(&synced_raw_id, TypedValue::Bitmap(stored_bitmap(&synced_raw_id) & !0x3F | imported)), &["id".into()]).unwrap();
    // A PostgreSQL-shaped row (no repair step there): the bitmap written as
    // Int, the type a BIGINT column reads back as. No database runs (Bob
    // 2026-10-05); the gate reads `Drawer::operational_bitmap` whatever the
    // backend, so this proves the type, not PostgreSQL itself.
    let postgres_id = capture(&coordinator, &handle, "Hal's birthday is June 20.", AdjectiveExportability::Public, Sensitivity::Normal);
    storage.row_store().update("drawers", BTreeMap::from([
            ("addedBy".to_string(), TypedValue::Text("vault-author".into())),
            ("operationalBitmap".to_string(), TypedValue::Int(stored_bitmap(&postgres_id) & !0x3F | imported))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(postgres_id.clone()))).unwrap();
    let rule_sources = [(&pre_upgrade_id, "Ed"), (&synced_seam_id, "Fay"), (&synced_raw_id, "Gus"), (&postgres_id, "Hal")];
    for (id, name) in rule_sources {
        let row = store.get_drawer(id).unwrap().expect("the drawer");
        assert!(row.matches_vault_import_rule(), "{name}");
        // Only the seam marks the row; the others reach the gate unmarked.
        assert_eq!(row.is_vault_class(), *id == synced_seam_id, "{name}");
    }
    let extractor = Arc::new(Extractor::new());
    coordinator.activate_fact_extractor(Arc::clone(&extractor) as Arc<dyn FactExtractor>, "jev-duty-test-v1", &handle).unwrap();
    coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();

    let seen = extractor.access.lock().unwrap().clone();
    assert!(seen["Zoë's birthday is June 20."].permits_leaving_device());
    assert!(!seen["Ada's birthday is June 20."].permits_leaving_device());
    assert!(!seen["Bo's birthday is June 20."].permits_leaving_device());
    assert!(seen["Cy's birthday is June 20."].vault_class && !seen["Cy's birthday is June 20."].permits_leaving_device());
    assert!(!seen["Di's birthday is June 20."].vault_class && seen["Di's birthday is June 20."].permits_leaving_device());
    for (_, name) in rule_sources {
        let access = seen[&format!("{name}'s birthday is June 20.")];
        assert!(access.vault_class && !access.permits_leaving_device(), "{name} never reaches the Jev stub");
    }
    let facts = store.all_kg_facts().unwrap();
    let band = |op: i64| (op >> 10) & 7;
    for id in [&open_id, &locked_id] {
        let jev = facts.iter().find(|fact| &fact.source_drawer_id == id).expect("the public source's fact");
        assert!(jev.is_judged_by_jev());
        assert_eq!(band(jev.operational_bitmap), KGConfidenceBand::High as i64);
    }
    for id in [&closed_id, &relabelled_id, &vault_id].into_iter().chain(rule_sources.iter().map(|(id, _)| *id)) {
        let fact = facts.iter().find(|fact| &fact.source_drawer_id == id).expect("the local source's fact");
        assert!(!fact.is_judged_by_jev());
        assert_eq!(band(fact.operational_bitmap), KGConfidenceBand::Low as i64);
    }
}

/// A shaped extractor standing in for the selected chain: it records each
/// source's posture and reports its one candidate as Jev-decided (0.8) when
/// the posture lets the text leave, else as the local judge's (0.42).
struct Extractor { spec: FactExtractorModelSpec, access: Mutex<BTreeMap<String, FactSourceAccess>> }
impl Extractor {
    fn new() -> Self { Self { spec: FactExtractorModelSpec { provider_id: "jev-test".into(), model_id: "jev-shaped-test".into(),
        model_version: "1".into(), schema_version: "canonical-facts-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 12_000, maximum_facts_per_source: 8 }, access: Mutex::new(BTreeMap::new()) } }
}
impl FactExtractor for Extractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn as_shaped(&self) -> Option<&dyn ShapedFactExtractor> { Some(self) }
    fn extract(&self, _: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        Err(FactExtractionError::InvalidRequest("the typed path only".into()))
    }
}
impl ShapedFactExtractor for Extractor {
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> {
        vec![FactShapeCapability { shape_ids: FactShapeCatalog::SHAPES.iter().map(|s| s.id.to_string()).collect(), languages: vec!["en".into()],
            text_only: true, maximum_input_tokens: 1024, supported_assertion_kinds: vec![FactAssertionKind::Asserted], template_adapter_id: "jev-test".into() }]
    }
    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError> {
        let text = request.request.source_text.clone();
        self.access.lock().unwrap().insert(text.clone(), request.source_access);
        let leaves = request.source_access.permits_leaving_device();
        let name: String = text.chars().take_while(|c| *c != '\'').collect();
        let candidate = FactCandidate { source_attribution_proof: None, subject: name, predicate: "birthday_on".into(),
            object: "June 20".into(), evidence_quote: text.clone(), confidence: if leaves { 0.8 } else { 0.42 },
            assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![] };
        let response = FactExtractionResponse { source_digest: request.request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(), schema_version: self.spec.schema_version.clone(),
            candidates: vec![candidate.clone()] };
        let value = CanonicalFactValue { template_payload: None, source_attribution_proof: None, catalog_id: FactShapeCatalog::CATALOG_ID.into(), catalog_digest: FactShapeCatalog::DIGEST.into(),
            shape_id: "birthday".into(), predicate_id: "birthday_on".into(), value_type: CanonicalFactValueType::Date,
            normalized_value: "--06-20".into(), temporal_precision: Some(CanonicalTemporalPrecision::MonthDay), assertion_kind: FactAssertionKind::Asserted,
            polarity: CanonicalFactPolarity::Positive, modality: CanonicalFactModality::Factual, attribution: Some("user".into()), payload_version: 1 };
        Ok(ShapedFactResult { canonical_candidates: vec![ShapedFactCandidate { candidate, canonical_value: value,
                judge_source: if leaves { FactJudgeSource::Jev } else { FactJudgeSource::Local } }], response,
            coverage: FactShapeCoverage { requested_shape_ids: request.shape_ids.clone(),
                covered_spans_by_shape: request.shape_ids.iter().map(|id| (id.clone(), request.request.eligible_source_spans.clone())).collect(),
                unsupported_shape_ids: vec![], unattempted_shape_ids: vec![], complete: true },
            rejected_reasons: vec![], outcome: ShapedFactOutcome::CompleteWithResults, stop_reason: None })
    }
}
