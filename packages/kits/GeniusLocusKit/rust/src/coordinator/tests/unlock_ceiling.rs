// codechi:test rit
//! Expunge and fact withdrawal against the caller's sensitivity unlock and exportable-only.
use super::*;
use super::support::*;

// GLKC-1: a .Restricted target above the caller's Elevated unlock is
// skipped and counted, never a not-found error (LOCUSKIT_SPEC § B-8c).
// The verb returns zero tombstoned and one skipped, and the
// row survives untouched. A genuinely absent id is still DrawerNotFound.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn expunge_skips_restricted_target_above_the_unlock_and_counts_it() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    let (coord, h) = open_one();

    let mut frame = cap_frame("restricted drawer that must not be tombstoned by an elevated caller");
    frame.sensitivity = AdjectiveSensitivity::Restricted;
    let stored = coord.capture(&h, frame, NOW).expect("capture");
    let row_id = stored.id.clone();

    let absent_id = uuid::Uuid::new_v4().to_string();
    coord
        .expunge(&h, &absent_id, "absent-row-probe", true, NOW, AdjectiveSensitivity::Elevated, false)
        .expect_err("a genuinely absent row must fail");

    let outcome = coord
        .expunge(&h, &row_id, "ceiling-probe", true, NOW, AdjectiveSensitivity::Elevated, false)
        .expect("a target above the unlock is skipped, not an error");
    assert_eq!(
        outcome,
        ExpungeVerbOutcome { refused_sibling_ids: Vec::new(), skipped_above_unlock: 1, skipped_not_exportable: 0, tombstoned_count: 0 },
        "zero tombstoned and one skipped"
    );

    // The row must survive the skip — non-tombstoned, content intact.
    let estate = coord.registry.get(&h).expect("estate in registry");
    let drawers = estate.all_drawers().expect("all_drawers");
    let row_after = drawers.iter().find(|d| d.id == row_id);
    assert!(row_after.is_some(), "the .restricted drawer must still exist after the skip");
    assert_ne!(
        row_after.unwrap().state(),
        locus_kit::adjectives::State::Tombstoned,
        "state must remain Active, not Tombstoned"
    );
    assert_eq!(
        row_after.unwrap().content, stored.content,
        "content must be byte-identical to what was captured"
    );

    // The same caller unlocked to Restricted can read the row, so it can
    // tombstone it.
    let unlocked = coord
        .expunge(&h, &row_id, "unlocked caller", true, NOW + 1, AdjectiveSensitivity::Restricted, false)
        .expect("a caller unlocked to the row's tier tombstones it");
    assert_eq!(unlocked.tombstoned_count, 1);
    assert_eq!(unlocked.skipped_above_unlock, 0);
}

// LOCUSKIT_SPEC § B-8c: `exportable_only` goes down to the storage
// tombstone. A private sibling of a public target is skipped and counted
// in ExpungeVerbOutcome::skipped_not_exportable, never named, and keeps
// its content; the public target is tombstoned. The ARIA door has no
// exportable-only setting, so this verb-level test covers the path.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn expunge_exportable_only_skips_a_non_public_sibling() {
    use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
    use uuid::Uuid;

    let (coord, h) = open_one();
    let lineage_id = Uuid::new_v4();
    let mut sibling_frame = cap_frame("private sibling — must survive");
    sibling_frame.exportability = AdjectiveExportability::Private;
    sibling_frame.lineage_id = Some(lineage_id);
    let sibling_id = coord.capture(&h, sibling_frame, NOW).expect("capture sibling").id;
    let mut target_frame = cap_frame("public target — tombstone me");
    target_frame.exportability = AdjectiveExportability::Public;
    target_frame.lineage_id = Some(lineage_id);
    let target_id = coord.capture(&h, target_frame, NOW + 1).expect("capture target").id;

    let outcome = coord
        .expunge(&h, &target_id, "exportable-only probe", true, NOW + 2, AdjectiveSensitivity::Elevated, true)
        .expect("a skip is not an error");
    assert_eq!(outcome.skipped_not_exportable, 1, "the private sibling is counted");
    assert_eq!(outcome.skipped_above_unlock, 0);
    assert!(outcome.refused_sibling_ids.is_empty(), "a skipped sibling is never named");
    assert_eq!(outcome.tombstoned_count, 1, "the public target is tombstoned");

    let estate = coord.registry.get(&h).expect("estate in registry");
    let sibling = estate.drawer_by_id(&sibling_id).expect("read").expect("sibling row");
    assert!(sibling.tombstoned_at.is_none(), "the private sibling is not tombstoned");
    assert_eq!(sibling.content, "private sibling — must survive");
}

// GLKC-1b: a .Restricted sibling in the same lineage as a .Normal target
// must survive the GLK tombstone verb byte-identical — the caller's
// Elevated unlock, which the verb passes to expunge_gated, must keep the
// lineage cascade from tombstoning any sibling whose tier exceeds it.
// The sibling's content, adjective_bitmap, operational_bitmap, and
// tombstoned_at must all be unchanged. The sibling is skipped and counted
// in ExpungeVerbOutcome.skipped_above_unlock, never named (LOCUSKIT_SPEC
// § B-8c), and the target is still tombstoned.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn expunge_sibling_above_the_unlock_is_skipped_byte_identical() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use uuid::Uuid;

    let (coord, h) = open_one();
    let lineage_id = Uuid::new_v4();

    // Target: .Normal sensitivity — the expunge caller can read this.
    let mut target_frame = cap_frame("normal-tier target — erase me");
    target_frame.sensitivity = AdjectiveSensitivity::Normal;
    target_frame.lineage_id = Some(lineage_id);
    let target_stored = coord.capture(&h, target_frame, NOW).expect("capture target");
    let target_id = target_stored.id.clone();

    // Sibling: .Restricted sensitivity — above the GLK .Elevated ceiling.
    let mut sibling_frame = cap_frame("restricted-tier sibling — must survive");
    sibling_frame.sensitivity = AdjectiveSensitivity::Restricted;
    sibling_frame.lineage_id = Some(lineage_id);
    let sibling_stored = coord.capture(&h, sibling_frame, NOW + 1).expect("capture sibling");
    let sibling_id = sibling_stored.id.clone();

    // Snapshot the sibling state before the expunge.
    let estate = coord.registry.get(&h).expect("estate in registry");
    let drawers_before = estate.all_drawers().expect("all_drawers before");
    let sib_before = drawers_before
        .iter()
        .find(|d| d.id == sibling_id)
        .expect("sibling must exist before expunge");
    let adj_before = sib_before.adjective_bitmap;
    let ops_before = sib_before.operational_bitmap;
    let content_before = sib_before.content.clone();

    // Tombstone the target under the Elevated unlock → the .Restricted
    // sibling must be skipped.
    let outcome = coord
        .expunge(&h, &target_id, "security ceiling test", true, NOW + 2, AdjectiveSensitivity::Elevated, false)
        .expect("expunge must succeed for the .Normal target");

    // The sibling is counted, not named; the target is tombstoned.
    assert_eq!(outcome.skipped_above_unlock, 1, "the .Restricted sibling is skipped and counted");
    assert!(outcome.refused_sibling_ids.is_empty(), "a skipped sibling is never named");
    assert_eq!(outcome.tombstoned_count, 1, "the target is tombstoned");

    // Target must be tombstoned.
    let drawers_after = estate.all_drawers().expect("all_drawers after");
    let target_after = drawers_after
        .iter()
        .find(|d| d.id == target_id)
        .expect("target must still exist as a tombstone");
    assert_eq!(
        target_after.state(),
        locus_kit::adjectives::State::Tombstoned,
        "target must be tombstoned by the expunge"
    );
    assert_eq!(target_after.content, "", "target content must be scrubbed");

    // Sibling must be byte-identical: no content write, no state write, no
    // audit entry recorded, tombstoned_at must remain None.
    let sib_after = drawers_after
        .iter()
        .find(|d| d.id == sibling_id)
        .expect("sibling must still exist after refused expunge");
    assert_eq!(
        sib_after.content, content_before,
        "refused sibling content must survive verbatim"
    );
    assert_eq!(
        sib_after.adjective_bitmap, adj_before,
        "refused sibling adjective_bitmap must be unchanged"
    );
    assert_eq!(
        sib_after.operational_bitmap, ops_before,
        "refused sibling operational_bitmap must be unchanged"
    );
    assert!(
        sib_after.tombstoned_at.is_none(),
        "refused sibling must not carry a tombstone timestamp"
    );
}

// GLKC-2: withdraw_kg_fact refuses a fact whose own adjective_sensitivity
// is Restricted (inherited from its Restricted source drawer via
// add_kg_fact's adjective-bitmap copy). Both the ceiling path and the
// absent-fact path route through remap, so the expected error is observed
// by calling the verb on a genuinely absent id and normalizing.
// The fact must remain active in storage after the refusal.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn withdraw_kg_fact_refuses_restricted_source_fact_with_absent_row_error() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    let (coord, h) = open_one();

    // Seed a .Restricted source drawer so the fact inherits its sensitivity
    // via add_kg_fact's adjective-bitmap inheritance path.
    let mut source_frame = cap_frame("restricted source drawer for kg fact ceiling test");
    source_frame.sensitivity = AdjectiveSensitivity::Restricted;
    let source = coord.capture(&h, source_frame, NOW).expect("capture source");

    let fact = coord
        .add_kg_fact(&h, "RestrictedEntity", "hasProperty", "SensitiveValue", &source.id, NOW)
        .expect("add_kg_fact");
    let fact_id = fact.id.clone();

    // Pin the inheritance: add_kg_fact copies the source drawer's adjective_bitmap.
    // The production ceiling check reads the fact's OWN adjective_sensitivity().
    // If this assertion fails, the inheritance path has changed and the test is
    // no longer exercising the ceiling for the intended reason.
    assert!(
        fact.adjective_sensitivity().raw_value()
            > AdjectiveSensitivity::Elevated.raw_value(),
        "the fact must inherit Restricted from its source drawer; got: {:?}",
        fact.adjective_sensitivity()
    );

    // Observe the absent-fact error from a fact that genuinely does not exist.
    let absent_id = uuid::Uuid::new_v4().to_string();
    let absent_err = coord
        .withdraw_kg_fact(&h, &absent_id, "absent-probe", None, NOW)
        .expect_err("a genuinely absent fact must fail");

    // Ceiling must produce the same error, routed through the same remap path.
    let ceiling_err = coord
        .withdraw_kg_fact(&h, &fact_id, "sensitivity-ceiling-tests", None, NOW)
        .expect_err(".restricted fact must be refused by withdraw_kg_fact");

    // Normalize: replace absent_id with fact_id in the observed absent error.
    let expected = match &absent_err {
        VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, reason }) => {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: verb.clone(),
                reason: reason.replace(&absent_id, &fact_id),
            })
        }
        other => panic!("unexpected absent-fact error shape: {other:?}"),
    };
    assert_eq!(ceiling_err, expected, "ceiling error must match absent-fact error");

    // The fact must survive the refusal — still active, not withdrawn.
    let estate = coord.registry.get(&h).expect("estate in registry");
    let all_facts = estate
        .all_kg_facts_including_retired()
        .expect("all_kg_facts_including_retired");
    let fact_after = all_facts.iter().find(|f| f.id == fact_id);
    assert!(fact_after.is_some(), "the .restricted fact must still exist after the refused retire");
    assert_eq!(
        fact_after.unwrap().state(),
        locus_kit::adjectives::State::Active,
        "state must remain Active, not Withdrawn"
    );
}
