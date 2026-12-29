// codechi:test zit
use super::*;
use super::test_support::*;

#[test]
fn fold_in_refused_flip_rolls_back() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, State::Pending);
        let before = snapshot(&f);
        let error = fold(&f).expect_err("pending predecessor must refuse fold-in");
        assert!(matches!(&error, LocusKitError::DisciplineViolation { from, to, reason }
            if *from == State::Pending.raw_value() && *to == State::Superseded.raw_value()
            && reason.contains("illegal state transition: pending --supersede-->")), "wrong refusal: {error:?}");
        assert_unchanged(&f, before, State::Pending);
    });
}
#[test]
fn fold_in_failed_consolidated_from_write_rolls_back() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, State::Active);
        let collision_id = format!("_consolidated_from:{}:{}", f.v2.id, f.constituents[2].id);
        // Reserve the third tunnel's primary key, leaving the first two writes
        // unobstructed. No missing endpoint is needed for this row-level fault.
        let collision = Tunnel::new(collision_id.clone(), "wing".into(), "room".into(),
            "wing".into(), "room".into(), "collision sentinel".into(), "fold-in-actor".into(), NOW);
        f.store.add_tunnel(&collision).unwrap();
        let before = snapshot(&f);
        let error = fold(&f).expect_err("duplicate third _consolidated_from id must refuse insert");
        let reason = format!("{error:?}");
        assert!(reason.contains(&collision_id) || reason.to_lowercase().contains("unique")
            || reason.to_lowercase().contains("duplicate"), "not a duplicate-key refusal: {error:?}");
        eprintln!("collision refusal: {error:?}");
        assert_unchanged(&f, before, State::Active);
    });
}
#[test]
fn fold_in_active_prior_supersedes_atomically() { run_backends(|sqlite| success(sqlite, State::Active)); }
#[test]
fn fold_in_contested_prior_supersedes_atomically() { run_backends(|sqlite| success(sqlite, State::Contested)); }
#[test]
fn fold_in_accepted_prior_supersedes_atomically() { run_backends(|sqlite| success(sqlite, State::Accepted)); }
#[test]
fn fold_in_superseded_prior_refused() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, State::Superseded);
        let before = snapshot(&f);
        let error = fold(&f).expect_err("superseded predecessor must refuse fold-in");
        assert!(matches!(&error, LocusKitError::DisciplineViolation { from, to, reason }
            if *from == State::Superseded.raw_value() && *to == State::Superseded.raw_value()
            && reason.contains("illegal state transition:")), "wrong refusal: {error:?}");
        assert_unchanged(&f, before, State::Superseded);
    });
}
