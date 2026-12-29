// codechi:test rit
//! Fact result proofs from both ports, and the receipt refusals, through this receiver.

use super::*;

#[test]
fn the_rust_section_is_what_this_port_writes() {
    let f = fixture();
    let written: Vec<String> = rust_produced(&f).iter().map(|r| serde_json::to_string(r).unwrap()).collect();
    let stored: Vec<String> = f["rustProduced"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    assert!(stored == written, "rustProduced is not what this port writes; it writes:\n{}", serde_json::to_string(&written).unwrap());
    assert!(written[2].contains("qualified-routing-v3:") && written[2].contains("qualified-exclusions-v2:"));
}

#[test]
fn a_swift_fact_result_proof_is_accepted_here() {
    let f = fixture();
    let envelopes: Vec<DerivationResult> = f["swiftProduced"].as_array().unwrap().iter()
        .map(|v| received_json::from_slice(v.as_str().unwrap().as_bytes()).unwrap()).collect();
    let fact = envelopes.last().unwrap();
    assert!(fact.coverage.reason.as_deref().unwrap().starts_with("qualified-exclusions-v2:"));
    let bytes = text(&f).len();
    // The cited qualification not yet accepted here: the result waits.
    let (storage, policies) = accept_receipts(&f, &envelopes, 0);
    assert_eq!(validate_qualification_exclusions(fact, storage.row_store().as_ref(), bytes, Some(&policies)).unwrap(),
        QualificationProof::Waiting);
    let (storage, policies) = accept_receipts(&f, &envelopes, envelopes.len() - 1);
    assert_eq!(validate_qualification_exclusions(fact, storage.row_store().as_ref(), bytes, Some(&policies)).unwrap(),
        QualificationProof::Valid);
    // Its exclusions are current against the same base key, and not against another.
    let shapes: BTreeSet<String> = ["birthday".to_string(), "work".to_string()].into();
    assert!(crate::fact_query_coverage::exclusions_current(fact, &shapes, Some(&base(&f))));
    let mut changed = base(&f); changed.target_policy_revision.push_str("-changed");
    assert!(!crate::fact_query_coverage::exclusions_current(fact, &shapes, Some(&changed)));
}

/// The check on this port's own section.
#[test]
fn a_rust_fact_result_proof_is_accepted_here() {
    let f = fixture();
    let envelopes = rust_produced(&f);
    let fact = envelopes.last().unwrap();
    let bytes = text(&f).len();
    let (storage, policies) = accept_receipts(&f, &envelopes, 1);
    assert_eq!(validate_qualification_exclusions(fact, storage.row_store().as_ref(), bytes, Some(&policies)).unwrap(),
        QualificationProof::Waiting, "the selection receipt is not accepted yet: the result waits");
    let (storage, policies) = accept_receipts(&f, &envelopes, 2);
    assert_eq!(validate_qualification_exclusions(fact, storage.row_store().as_ref(), bytes, Some(&policies)).unwrap(),
        QualificationProof::Valid);
    let shapes: BTreeSet<String> = ["birthday".to_string(), "work".to_string()].into();
    assert!(crate::fact_query_coverage::exclusions_current(fact, &shapes, Some(&base(&f))));
}

/// The receipt refusals, each fed the exact input it refuses.
#[test]
fn receipt_refusals() {
    let f = fixture();
    let envelopes = rust_produced(&f);
    let (text, n) = (text(&f), text(&f).len());
    // A chunk negative filed under the base whole-source key gets no policy:
    // a chunk never occupies the base decision.
    let chunk = &envelopes[0];
    let at_base = DerivationResult::new(base(&f), &chunk.producer_device_id, &chunk.package_id,
        &chunk.provider_recipe_id, &chunk.quality_profile_id, chunk.outcome, chunk.coverage.clone(), vec![], 1_003).unwrap();
    assert!(policies(&f).policy(&at_base).is_none());
    assert!(policies(&f).policy(chunk).is_some());
    // A template-selection reason that holds no valid selection is refused as
    // such, even with a whole-source coverage that would otherwise be ready.
    let all: Vec<String> = FactShapeCatalog::SHAPES.iter().map(|s| s.id.into()).collect();
    let whole = DerivationCoverage::new(all.clone(), all.iter().map(|s| (s.clone(), vec![SourceByteRange::new(0, n as i64)])).collect(),
        vec![], true, Some("template-selection-v1:[\"catalog\",[\"b\",\"a\"],{\"start\":0,\"end\":4}]".into()));
    let forged = DerivationResult::new(base(&f), "rust-peer", "classifier-package", "classifier-recipe",
        f["classifierProfile"].as_str().unwrap(), DerivationOutcome::CompleteEmpty, whole, vec![], 1_004).unwrap();
    let (storage, _) = accept_receipts(&f, &envelopes, 0);
    let store = DerivationStore::new(storage);
    store.stage(&forged).unwrap();
    let base_policy = policies(&f).accepted[0].clone();
    let prepared = store.prepare(&forged.result_id, Some(&DerivationSourceSnapshot::new(revision(&f), &text, true, true)),
        &base_policy, None).unwrap();
    assert_eq!((prepared.disposition, prepared.reason.as_deref()),
        (DerivationDisposition::Invalid, Some("invalid_template_selection")));
    // A clause shape the fact result did not request is refused.
    let fact = &envelopes[2];
    let (accepted, receiver) = accept_receipts(&f, &envelopes, 2);
    assert_eq!(validate_qualification_exclusions(fact, accepted.row_store().as_ref(), n, Some(&receiver)).unwrap(),
        QualificationProof::Valid);
    let mut narrowed = fact.coverage.clone();
    narrowed.requested_shape_ids.retain(|s| s != "work");
    narrowed.covered_ranges_by_shape.remove("work");
    let unrequested = DerivationResult::new(fact.work_key.clone(), &fact.producer_device_id, &fact.package_id,
        &fact.provider_recipe_id, &fact.quality_profile_id, fact.outcome, narrowed, vec![], fact.created_at).unwrap();
    assert_eq!(validate_qualification_exclusions(&unrequested, accepted.row_store().as_ref(), n, Some(&receiver)).unwrap(),
        QualificationProof::Refused);
    // A digest nothing accepted here waits for its receipt; a
    // refusal elsewhere in the same reason still wins, and a result for
    // another source revision than the cited pointers' is refused.
    let reason = fact.coverage.reason.clone().unwrap();
    let chunk_digest = envelopes[0].work_key.digest().unwrap();
    let variant = |reason: String, revision: Option<SourceRevision>| {
        let mut work = fact.work_key.clone();
        if let Some(revision) = revision { work.source_revision = revision; }
        let mut coverage = fact.coverage.clone(); coverage.reason = Some(reason);
        DerivationResult::new(work, &fact.producer_device_id, &fact.package_id, &fact.provider_recipe_id,
            &fact.quality_profile_id, fact.outcome, coverage, vec![], fact.created_at).unwrap()
    };
    let check = |result: &DerivationResult|
        validate_qualification_exclusions(result, accepted.row_store().as_ref(), n, Some(&receiver)).unwrap();
    let unknown = reason.replace(&chunk_digest, &"c".repeat(64));
    assert_eq!(check(&variant(unknown.clone(), None)), QualificationProof::Waiting);
    assert_eq!(check(&variant(unknown.replace("meeting-v1", "meeting-v2"), None)), QualificationProof::Refused);
    let other = SourceRevision::new(f["estateId"].as_str().unwrap(), f["sourceId"].as_str().unwrap(),
        "b".repeat(64), "content-kind:0");
    assert_eq!(check(&variant(reason.clone(), Some(other))), QualificationProof::Refused);
    // A dangling pointer (the chunk receipt's row gone after it was
    // accepted) waits too.
    accepted.row_store().delete("derivation_results",&StoragePredicate::Eq(Column::new("derivation_results","id"),
        TypedValue::Text(envelopes[0].result_id.clone()))).unwrap();
    assert_eq!(accepted.row_store().query("derivation_acceptance",Some(&eq("derivation_acceptance","work_key_digest",&chunk_digest)),
        &[],Some(1),None).unwrap().len(),1,"the pointer survives: this is the dangling case");
    assert_eq!(check(&variant(reason, None)), QualificationProof::Waiting);
    // A chunk scope is read in canonical numbers only.
    let scoped = |reason: &str| DerivationCoverage::new(vec!["work".into()],
        BTreeMap::from([("work".to_string(), vec![SourceByteRange::new(0, 12)])]),
        vec![SourceByteRange::new(12, n as i64)], true, Some(reason.into()));
    assert_eq!(scoped("qualification-scope-v1:0:12").qualification_scope(n), Some(SourceByteRange::new(0, 12)));
    for reason in ["qualification-scope-v1:+0:12", "qualification-scope-v1:-0:12", "qualification-scope-v1:00:12",
        "qualification-scope-v1:0:012", "qualification-scope-v1:0:+12"] {
        assert_eq!(scoped(reason).qualification_scope(n), None, "{reason}");
    }
}
