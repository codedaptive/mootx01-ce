// codechi:test rit
// G7: the identity-refresh branch admits exactly Cluster A held rows.
// Past 150 lines: G7's three tests and the 64-line refresh fixture only they use.

use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use convergence_kit::record::SyncValueMap;
use genius_locus_kit::{
    derivation_receiver::DerivationReceiverPolicies,
    derivations::{DerivationAcceptancePolicy, DerivationDisposition}};
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use persistence_kit::{StorageRow, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

use super::support::{a_quality, assert_declared_set, sweep_outcomes};

/// G7: B holds the fact row from the first accepted result, with its marker naming
/// that result. A re-extracts and ships a refreshed result. B's held row is set to
/// state raw `raw` before the refresh arrives, and the returned disposition is the
/// refreshed result's. The mismatched marker sends the decision to the identity-
/// refresh branch of `received_fact_rows` in derivation_receiver/received_fact_rows.rs, which reads the held state.
fn refresh_outcome_for_held_state(raw: i64) -> Result<DerivationDisposition, String> {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW).unwrap(),
        DerivationDisposition::Accepted, "fixture: the first result must be accepted");
    let id = visible(&b, &source_id)[0].id.clone();

    let mut second = BirthdayExtractor::new();
    second.spec.model_id = "birthday-second".into();
    second.confidence = 0.65;
    a.coordinator.activate_fact_extractor(Arc::new(second), "p14-second-recipe", &a.handle).unwrap();
    assert_eq!(a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW + 10_000).unwrap().completed_sources, 1);
    let refreshed = a.coordinator.accepted_fact_derivation(&a.handle, &source_id).unwrap().unwrap();

    // Stamp the refreshed rows at A's re-extraction instant above, later than
    // the first result's SENT_AT rows.
    let millis = NOW + 10_000;
    let keyed = |row: &StorageRow, column: &str, value: &str| row.get(column) == Some(&TypedValue::Text(value.into()));
    for (table, column, value) in [("derivation_results", "id", refreshed.result_id.as_str()),
        ("derivation_result_parts", "result_id", refreshed.result_id.as_str()), ("kg_facts", "id", id.as_str()),
        ("fact_derivation_bindings", "id", id.as_str()), ("kg_fact_canonical_values", "fact_id", id.as_str())] {
        let primary = if table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
        for values in rows(&a, table).into_iter().filter(|row| keyed(row, column, value)) {
            let key = match values.get(primary).unwrap() {
                TypedValue::Uuid(id) => *id,
                TypedValue::Text(id) => Uuid::parse_str(id).expect("sync key must be UUID"),
                other => panic!("unexpected sync key: {other:?}"),
            };
            sequence += 1;
            a.engine.enqueue(SyncRecord::new(table, SyncEventKind::Update, key,
                Some(SyncValueMap::from_typed(values.values)), HLC { physical_time: millis,
                    logical_count: sequence as i32, node_id: 14 }, manifest().schema_version, KIT)).unwrap();
        }
    }
    a.engine.push().unwrap();
    b.engine.pull().unwrap();

    // The held row's state under test: only bits 0-5 change, its sensitivity tier stays.
    // Its trust (bits 18-23) stays as received too, which is why raw 3 is an accepted
    // row whose trust is outside canonical, derived and proposed (see `refresh_reached_gate`).
    let held = rows(&b, "kg_facts").into_iter().find(|row| keyed(row, "id", &id)).unwrap();
    let prior = match held.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(n) | TypedValue::Int(n)) => *n,
        other => panic!("missing adjective bitmap: {other:?}"),
    };
    b.storage.row_store().update("kg_facts",
        BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap((prior & !63) | raw))]),
        &persistence_kit::StoragePredicate::Eq(persistence_kit::Column::new("kg_facts", "id"), TypedValue::Text(id.clone()))).unwrap();

    // B's stored canonical value differs from the new artifact's, as in the
    // identity-refresh test this mirrors, so the refresh has a value to rewrite.
    let mut altered = FactCanonicalValueStore::values(b.storage.row_store().as_ref(), std::slice::from_ref(&id)).unwrap()
        .remove(&id).unwrap();
    altered.normalized_value = "June 21".into();
    FactCanonicalValueStore::insert(b.storage.row_store().as_ref(), &id, &altered).unwrap();

    let work = refreshed.work_key.clone();
    let ranks = BTreeMap::from([(a_quality(&a, &result_id), 1), (refreshed.quality_profile_id.clone(), 2)]);
    let refreshed_policies = DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(work.task_id,
        work.semantic_recipe_id, work.catalog_id, work.target_policy_revision, ranks)], vec![]);
    b.coordinator.accept_transferred_derivation(&b.handle, &refreshed.result_id, &refreshed_policies, NOW)
        .map_err(|error| error.to_string())
}

/// G7 control: a held row in Cluster A (raw 0) takes the refresh. Proves the
/// fixture reaches the identity-refresh branch, so a refusal for another raw is a
/// real answer and not a dark lane.
#[test]
fn g7_control_refresh_of_cluster_a_held_row_is_accepted() {
    assert_eq!(refresh_outcome_for_held_state(0), Ok(DerivationDisposition::Accepted),
        "control: a Cluster A held row must accept the refreshed result");
}

/// Whether a G7 refresh outcome shows the held row got past GeniusLocusKit's own
/// identity-refresh gate (the Cluster A check, with the withdrawn-machine-row
/// exception, in derivation_receiver/received_fact_rows.rs). Two outcomes count:
///
/// - `Ok(Accepted)`: the refresh was written.
/// - `Ok(Refused)`: LocusKit's audit gate refused the refresh. That audit runs only
///   on a row GeniusLocusKit's gate admitted; GeniusLocusKit's own gate declines a
///   row as `Waiting` (`received_fact_rows` returns `Ok(false)`), never `Refused`.
///   `Refused` also comes from the policy and proof checks before the refresh and from
///   the commit-time source check inside it (`DerivationStore::commit`, store.rs
///   `source_disposition`). The sweep changes only the held `kg_facts` state bits, not
///   the source drawer, and the raw 0 control is `Accepted`, so none of those refuse
///   in this sweep: `Refused` here is LocusKit's audit gate, and the row got past
///   GeniusLocusKit's gate.
///
/// SubstrateLib's table carries `Mutate` on every state this gate writes: self-loops
/// on pending, contested and accepted, beside active. So no written row
/// meets a transition-table refusal (`<state> --mutate-->`); that text is not
/// admission. Raws 0, 1 and 2 are written (`Ok(Accepted)`). Raw 18, the withdrawn
/// machine row, is accepted without a write: the receiver skips it
/// (derivation_receiver/received_fact_rows.rs) and its table has no withdrawn
/// `Mutate`. Raw 3 is an accepted row, and
/// `refresh_outcome_for_held_state` rewrites only its state bits 0-5, so its trust
/// (bits 18-23) stays as received. The refresh writes no adjective bits, so
/// LocusKit S-1 finds an accepted row whose trust is not canonical, derived or
/// proposed and refuses the refresh, which the receiver returns as `Ok(Refused)`.
/// The row fails LocusKit's S-1, not GeniusLocusKit's gate.
///
/// Every other disposition (`Waiting` is GeniusLocusKit's own gate declining) and
/// every `Err` are not admission, so the set assertion still fails on them.
fn refresh_reached_gate(outcome: &Result<DerivationDisposition, String>) -> bool {
    matches!(outcome, Ok(DerivationDisposition::Accepted | DerivationDisposition::Refused))
}

/// G7 measures reader admission, including the withdrawn-machine-row exception,
/// through `refresh_reached_gate`. Cluster A is admitted: raws 0-3 and the
/// withdrawn machine row (raw 18); raw 3 counts as `Ok(Refused)`, LocusKit's S-1
/// refusal of the refresh. Every other outcome is not admission and is exposed by
/// the set assertion.
#[test]
fn g7_refresh_branch_admits_exactly_cluster_a() {
    let outcomes = sweep_outcomes(refresh_outcome_for_held_state);
    let admitted = outcomes.iter()
        .filter_map(|(raw, outcome)| refresh_reached_gate(outcome).then_some(*raw)).collect();
    assert_declared_set("G7 identity-refresh branch", &outcomes, &admitted,
        &BTreeSet::from([0, 1, 2, 3, 18]));
}

/// The admission predicate counts `Ok(Accepted)` (the refresh was written) and
/// `Ok(Refused)` (LocusKit's audit gate refused the refresh, which raw 3 returns).
/// Every other disposition, including `Waiting` from GeniusLocusKit's own gate, and
/// every error stay not-admitted, so they fail the G7 set assertion.
#[test]
fn g7_reached_gate_counts_only_downstream_lifecycle_refusals() {
    let rows: [(Result<DerivationDisposition, String>, bool); 8] = [
        (Ok(DerivationDisposition::Accepted), true),
        (Ok(DerivationDisposition::Refused), true),
        (Ok(DerivationDisposition::Ready), false),
        (Ok(DerivationDisposition::Waiting), false),
        (Ok(DerivationDisposition::Stale), false),
        (Ok(DerivationDisposition::Invalid), false),
        (Ok(DerivationDisposition::Retained), false),
        (Err("DatabaseUnavailable: transaction conflict: some other storage conflict".to_string()), false),
    ];
    for (outcome, admitted) in rows {
        assert_eq!(refresh_reached_gate(&outcome), admitted, "{outcome:?}");
    }
}
