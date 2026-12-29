// codechi:test zit
use super::*;
use super::test_support::*;

/// A failed _consolidated_from write leaves no vague drawer, no orphan tunnel and no bit 21.
#[test]
fn consolidation_failed_consolidated_from_write_rolls_back() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, State::Active);
        let mut vague = drawer("consolidated vague");
        vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        let collision_id = format!("_consolidated_from:{}:{}", vague.id, f.constituents[2].id);
        // Reserve the third tunnel's primary key, as the fold-in model does.
        let collision = Tunnel::new(collision_id.clone(), "wing".into(), "room".into(),
            "wing".into(), "room".into(), "collision sentinel".into(), "fold-in-actor".into(), NOW);
        f.store.add_tunnel(&collision).unwrap();
        let ids: Vec<&str> = f.constituents.iter().map(|d| d.id.as_str()).collect();
        let result = f.store.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
        let refused = result.as_ref().err().is_some_and(|e| {
            let text = format!("{e:?}");
            text.contains(&collision_id) || text.to_lowercase().contains("unique")
                || text.to_lowercase().contains("duplicate")
        });
        let vague_absent = f.store.get_drawer(&vague.id).unwrap().is_none();
        let prefix = format!("_consolidated_from:{}:", vague.id);
        let orphans: Vec<String> = f.store.all_tunnels().unwrap().into_iter().map(|t| t.id)
            .filter(|id| id.starts_with(&prefix) && *id != collision_id).collect();
        let marked: Vec<String> = f.constituents.iter()
            .filter(|d| represented_by_vague(&*f.store, &d.id)).map(|d| d.id.clone()).collect();
        assert!(refused && vague_absent && orphans.is_empty() && marked.is_empty(),
            "consolidation rollback violated: refused={refused}, vague_absent={vague_absent}, \
             orphan_consolidated_from_tunnels={orphans:?}, constituents_with_bit21={marked:?}, \
             consolidate_result={result:?}");
    });
}

#[test]
fn consolidation_into_lineage_with_active_drawer_is_refused() { consolidation_into_living_lineage_refused(State::Active); }
#[test]
fn consolidation_into_lineage_with_pending_drawer_is_refused() { consolidation_into_living_lineage_refused(State::Pending); }
#[test]
fn consolidation_into_lineage_with_contested_drawer_is_refused() { consolidation_into_living_lineage_refused(State::Contested); }
#[test]
fn consolidation_into_lineage_with_accepted_drawer_is_refused() { consolidation_into_living_lineage_refused(State::Accepted); }

/// The living-lineage check runs before the constituent reads, so a missing constituent is not reached
/// (LOCUSKIT_SPEC § 5, Consolidation).
#[test]
fn consolidation_into_living_lineage_with_missing_constituent_is_refused() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, State::Active);
        let mut vague = drawer("vague into a living lineage with a missing constituent");
        vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        vague.lineage_id = f.prior.lineage_id;
        let mut ids: Vec<&str> = f.constituents.iter().map(|d| d.id.as_str()).collect();
        ids.push(MISSING_CONSTITUENT_ID);
        let before = footprint(&f);
        let result = f.store.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
        let after = footprint(&f);
        let mut violations = footprint_violations(&before, &after, None);
        if !matches!(&result, Err(LocusKitError::InvalidContent(reason)) if reason == LIVING_LINEAGE_REFUSAL) {
            violations.push(format!("consolidation refusal wrong: {result:?}"));
        }
        assert!(violations.is_empty(), "living-lineage refusal with a missing constituent: {}", violations.join("; "));
    });
}
/// With no living drawer in its lineage, the constituent reads run, so a missing constituent is DrawerNotFound
/// (LOCUSKIT_SPEC § 5, Consolidation).
#[test]
fn consolidation_into_clean_lineage_with_missing_constituent_throws_drawer_not_found() {
    run_backends(|sqlite| {
        let f = fixture(sqlite, State::Active);
        let mut vague = drawer("vague into a clean lineage with a missing constituent");
        vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        assert_ne!(vague.lineage_id, f.prior.lineage_id, "the vague drawer must start in a clean lineage");
        let mut ids: Vec<&str> = f.constituents.iter().map(|d| d.id.as_str()).collect();
        ids.push(MISSING_CONSTITUENT_ID);
        let before = footprint(&f);
        let result = f.store.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
        let after = footprint(&f);
        let mut violations = footprint_violations(&before, &after, None);
        if !matches!(&result, Err(LocusKitError::DrawerNotFound { id }) if id == MISSING_CONSTITUENT_ID) {
            violations.push(format!("consolidation refusal wrong: {result:?}"));
        }
        assert!(violations.is_empty(), "clean-lineage missing constituent: {}", violations.join("; "));
    });
}

/// R-258 item 2: a lineage that holds only historical rows still captures, with no predecessor.
#[test]
fn consolidation_into_historical_only_lineage_captures_with_no_predecessor() {
    run_backends(|sqlite| {
        for state in [State::Superseded, State::Decayed, State::Withdrawn, State::Expired, State::Rejected] {
            let f = fixture(sqlite, state);
            let mut vague = drawer("vague into a historical lineage");
            vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
            vague.lineage_id = f.prior.lineage_id;
            let ids: Vec<&str> = f.constituents.iter().map(|d| d.id.as_str()).collect();
            let result = f.store.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
            let mut violations = Vec::new();
            if let Err(error) = &result { violations.push(format!("consolidation refused: {error:?}")); }
            if f.store.get_drawer(&vague.id).unwrap().is_none() { violations.push("vague drawer not captured".to_string()); }
            let supersedes = f.store.all_tunnels().unwrap().iter()
                .filter(|t| t.kind == TunnelKind::Supersedes && t.target_drawer_id.as_deref() == Some(f.prior.id.as_str()))
                .count();
            if supersedes != 0 { violations.push(format!("{supersedes} supersedes tunnel(s) to the historical prior")); }
            if f.store.get_drawer(&f.prior.id).unwrap().unwrap().state() != state {
                violations.push("historical prior changed state".to_string());
            }
            assert!(violations.is_empty(), "historical lineage in {state:?}: {}", violations.join("; "));
        }
    });
}
