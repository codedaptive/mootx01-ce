// codechi:test rit
//! A demoted fact keeps its floor, and a re-grade counts the facts a floor held up.
//!
//! The filed-access floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor and Upgrade)

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::frames::MutationKind;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{
    ACCEPTED, ACCESS, CONTESTED_RAW, MUTATE_NOW, REGRADED, SECRET, add_accepted, bits, file, fixture,
    regrade_source, row, with,
};

#[test]
fn a_demoted_fact_never_ends_looser_than_its_accepted_access() {
    use locus_kit::fact_source_regrade::{is_public, sensitivity_rank};
    for path in ["local", "peer"] {
        let f = fixture();
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
        let accepted = add_accepted(&f, ACCEPTED);
        let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
        let never_looser = |step: &str| {
            let fact = bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap");
            assert!(sensitivity_rank(fact) >= sensitivity_rank(accepted), "{path} {step}: sensitivity");
            assert!(!is_public(fact), "{path} {step}: private, as it was accepted");
            assert!((fact >> 18) & 63 >= (accepted >> 18) & 63, "{path} {step}: trust");
        };
        // A tightening demotes it.
        regrade_source(&f, path, with(source, Some(16), None, None));
        let fact = row(&f.storage, "kg_facts", ACCEPTED);
        assert_eq!(bits(&fact, "adjectiveBitmap") & 63, CONTESTED_RAW);
        assert_eq!(KGFact::access_floor_of(bits(&fact, "operationalBitmap")), Some(accepted & ACCESS),
            "{path}: the floor is the access it held while accepted, on every field");
        never_looser("demoted");
        // A relaxation: the source back to normal and made public.
        regrade_source(&f, path, with(source, None, Some(32), None));
        never_looser("relaxed");
        assert_eq!(bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap") & ACCESS, accepted & ACCESS,
            "{path}: back to its accepted access");
        // An unrelated tightening.
        regrade_source(&f, path, with(source, None, Some(32), Some(4)));
        never_looser("tightened again");
        assert_eq!((bits(&row(&f.storage, "kg_facts", ACCEPTED), "adjectiveBitmap") >> 18) & 63, 4);
    }
}

#[test]
fn a_regrade_counts_the_facts_whose_floor_stopped_a_relaxation_the_count_it_logs_beside_the_demotions() {
    use locus_kit::fact_source_regrade::{apply, estate_identity, floor_held, regraded, Outcome};
    use substrate_types::hlc::HLCGenerator;
    let f = fixture();
    let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    file(&f, SECRET, with(source & !63, Some(48), None, None), 0);
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, MUTATE_NOW).unwrap();
    let tightened = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    // The relaxation back to normal, applied as the drawer write applies it.
    let mut outcome = Outcome::default();
    f.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(source))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(f.source.id.clone())))?;
        let (estate_uuid, _) = estate_identity(txn.row_store().as_ref())?;
        // The count does not depend on the stamps, only on each event having one.
        let mut clock = HLCGenerator::new(7);
        outcome = apply(&f.source.id, Some(tightened), txn.row_store().as_ref(), txn.audit_log().as_ref(), estate_uuid,
            "test", regraded, false, &mut || Ok(clock.send(1_800_000_000_000).expect("the test clock draws")))?;
        Ok(())
    }).unwrap();
    assert_eq!(outcome, Outcome { regraded: REGRADED.len(), demoted: 0, held_up: 1 },
        "the secret fact is held at its floor, the facts filed under the source relax");
    assert_eq!((bits(&row(&f.storage, "kg_facts", SECRET), "adjectiveBitmap") >> 6) & 63, 48);
    // The line the store and the seam log (`Outcome::summary`).
    assert_eq!(outcome.summary().as_deref(),
        Some(format!("{} fact(s) re-graded, 0 accepted fact(s) contested, 1 fact(s) held at their filed-access floor", REGRADED.len()).as_str()));
    assert_eq!(Outcome { regraded: 3, ..Outcome::default() }.summary(), None, "nothing demoted or held up is not logged");
    assert!(Outcome { demoted: 1, ..Outcome::default() }.summary().is_some());
    assert!(floor_held(with(0, None, Some(0), None), with(0, None, Some(32), None), with(0, None, Some(0), None)));
    assert!(!floor_held(with(0, Some(16), None, None), with(0, Some(32), None, None), with(0, Some(48), None, None)),
        "a tightening is never held up");
}
