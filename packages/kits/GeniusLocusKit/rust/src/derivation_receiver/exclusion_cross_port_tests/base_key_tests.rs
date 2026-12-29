// codechi:test rit
//! The qualification base key computed from its identity inputs, and a configured receiver.

use super::*;

/// A qualifier carrying the fixture's identity inputs.
struct FixtureQualifier(serde_json::Value);
impl fact_extraction_kit::FactQualifier for FixtureQualifier {
    fn execution_identity(&self) -> Option<String> { self.0["executionIdentity"].as_str().map(str::to_string) }
    fn package_id(&self) -> &str { self.0["packageId"].as_str().unwrap() }
    fn provider_recipe_id(&self) -> &str { self.0["providerRecipeId"].as_str().unwrap() }
    fn task_recipe_id(&self) -> &str { self.0["taskRecipeId"].as_str().unwrap() }
    fn qualify(&self, _: &fact_extraction_kit::FactQualificationRequest)
        -> Result<fact_extraction_kit::FactQualificationResult, fact_extraction_kit::FactExtractionError> {
        panic!("the work key never runs the qualifier")
    }
}
/// The whole-source qualification key this port computes from the
/// fixture's identity inputs.
fn computed_base(f: &serde_json::Value) -> WorkKey {
    let p = &f["policy"];
    let policy = fact_extraction_kit::FactQualificationPolicy {
        mode: match p["mode"].as_str().unwrap() { "filter" => fact_extraction_kit::FactQualificationMode::Filter,
            _ => fact_extraction_kit::FactQualificationMode::Shadow },
        profile_id: p["profileId"].as_str().unwrap().into(),
        qualified_for_filtering: p["qualifiedForFiltering"].as_bool().unwrap(),
        languages: p["languages"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_string()).collect(),
        positive_threshold: p["positiveThreshold"].as_f64().unwrap(),
        negative_threshold: p["negativeThreshold"].as_f64().unwrap(),
    };
    FactQualificationDerivation::work_key_for_revision(revision(f), &FixtureQualifier(f["qualifier"].clone()),
        &policy, f["languageHint"].as_str())
}

/// The fixture's base key is the one this port computes from the identity
/// inputs.
#[test]
fn the_base_key_is_computed_from_the_identity_inputs() {
    let f = fixture();
    assert_eq!(computed_base(&f), base(&f));
}

/// A receiver configured from the fixture's `qualified-workers.json`
/// accepts Swift's receipt and fact result through its policy step
/// (trusted profiles and the typed revision), the proof check and the
/// commit, and then reads the result as this port's current typed result,
/// its exclusions current against the base key this port computes.
#[test]
fn a_configured_receiver_accepts_the_swift_fact_result() {
    let f = fixture();
    let configured = crate::derivation_receiver_configuration::DerivationReceiverConfiguration::from_json(
        &serde_json::to_vec(&f["receiverConfiguration"]).unwrap()).unwrap().policies;
    let envelopes: Vec<DerivationResult> = f["swiftProduced"].as_array().unwrap().iter()
        .map(|v| received_json::from_slice(v.as_str().unwrap().as_bytes()).unwrap()).collect();
    let fact = envelopes.last().unwrap();
    let typed = WorkKey::new(revision(&f), FactDerivationAdapter::TASK_ID, FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID,
        FactShapeCatalog::CATALOG_ID, FactDerivationAdapter::typed_target_policy_revision());
    assert_eq!(fact.work_key, typed, "Swift files under this port's typed work key");
    let drawers = locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(1_700_000_000_000, None).unwrap();
    let storage = drawers.storage().unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    let store = DerivationStore::new(storage.clone());
    let snapshot = DerivationSourceSnapshot::new(revision(&f), text(&f), true, true);
    for envelope in &envelopes {
        store.stage(envelope).unwrap();
        let policy = configured.policy(envelope).unwrap_or_else(|| panic!("the policy step admits {}", envelope.work_key.task_id));
        let prepared = store.prepare(&envelope.result_id, Some(&snapshot), &policy, None).unwrap().prepared.expect("ready");
        if envelope.result_id == fact.result_id {
            assert_eq!(validate_qualification_exclusions(fact, storage.row_store().as_ref(), text(&f).len(), Some(&configured)).unwrap(),
                QualificationProof::Valid);
        }
        storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            assert_eq!(DerivationStore::commit(&prepared, &snapshot, tx.row_store().as_ref()).unwrap(), DerivationDisposition::Accepted);
            Ok(())
        }).unwrap();
    }
    let accepted = store.accepted(&typed).unwrap().expect("the Swift result is this port's current typed result");
    assert_eq!(accepted.result_id, fact.result_id);
    let shapes: BTreeSet<String> = ["birthday".to_string(), "work".to_string()].into();
    assert!(crate::fact_query_coverage::exclusions_current(&accepted, &shapes, Some(&computed_base(&f))));
}
