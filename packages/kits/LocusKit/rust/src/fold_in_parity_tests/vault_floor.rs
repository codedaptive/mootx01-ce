// codechi:test zit
use super::*;
use super::test_support::*;

/// A vault-class refusal leaves nothing written, in both consolidation and fold-in.
#[test]
fn vault_class_refusal_leaves_nothing_written() {
    run_backends(|sqlite| {
        let mut violations = consolidation_vault_refusal(sqlite);
        violations.extend(fold_in_vault_refusal(sqlite));
        assert!(violations.is_empty(), "vault refusal wrote state: {}", violations.join("; "));
    });
}

/// R-258 item 1: the consolidation floor sees a constituent marked after the call starts, so it refuses.
#[test]
fn consolidation_vault_floor_sees_constituent_mark_raised_in_transaction() {
    run_backends(|sqlite| {
        let mark: Mark = Arc::new(Mutex::new(None));
        let (store, path) = marked_store(sqlite, mark.clone());
        let f = fixture_on(store, path, State::Active, 0, Uuid::new_v4());
        arm_mark(&f, &mark, &f.constituents[0].id);
        let mut vague = drawer("consolidated vague");
        vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        let ids: Vec<&str> = f.constituents.iter().map(|d| d.id.as_str()).collect();
        let before = footprint(&f);
        let result = f.store.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
        let after = footprint(&f);
        let mut violations = footprint_violations(&before, &after, Some(&f.constituents[0].id));
        if !matches!(&result, Err(LocusKitError::InvalidContent(reason)) if reason.contains("bit 30")) {
            violations.push(format!("consolidation refusal wrong: {result:?}"));
        }
        assert!(violations.is_empty(), "consolidation floor read outside the transaction: {}", violations.join("; "));
    });
}

/// R-258 item 1: the fold-in floor sees a constituent marked after the call starts, so it refuses.
#[test]
fn fold_in_vault_floor_sees_constituent_mark_raised_in_transaction() {
    run_backends(|sqlite| {
        let mark: Mark = Arc::new(Mutex::new(None));
        let (store, path) = marked_store(sqlite, mark.clone());
        let f = fixture_on(store, path, State::Active, 0, Uuid::new_v4());
        arm_mark(&f, &mark, &f.constituents[0].id);
        let before = footprint(&f);
        let result = fold(&f);
        let after = footprint(&f);
        let mut violations = footprint_violations(&before, &after, Some(&f.constituents[0].id));
        if !matches!(&result, Err(LocusKitError::InvalidContent(reason)) if reason.contains("bit 30")) {
            violations.push(format!("fold-in refusal wrong: {result:?}"));
        }
        assert!(violations.is_empty(), "fold-in floor read outside the transaction: {}", violations.join("; "));
    });
}

/// R-258 item 1: the fold-in floor sees the prior marked after the call starts, so it refuses.
#[test]
fn fold_in_vault_floor_sees_prior_mark_raised_in_transaction() {
    run_backends(|sqlite| {
        let mark: Mark = Arc::new(Mutex::new(None));
        let (store, path) = marked_store(sqlite, mark.clone());
        let f = fixture_on(store, path, State::Active, 0, Uuid::new_v4());
        arm_mark(&f, &mark, &f.prior.id);
        let before = footprint(&f);
        let result = fold(&f);
        let after = footprint(&f);
        let mut violations = footprint_violations(&before, &after, Some(&f.prior.id));
        if !matches!(&result, Err(LocusKitError::InvalidContent(reason)) if reason.contains("bit 30")) {
            violations.push(format!("fold-in refusal wrong: {result:?}"));
        }
        assert!(violations.is_empty(), "fold-in prior read outside the transaction: {}", violations.join("; "));
    });
}
