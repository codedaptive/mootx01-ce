// codechi:test zit
use super::support::{env, file, texts, Env, NOW};

/// Drawer rows read by an import tail over `wings` wings of four sources
/// each, with the inline limit at 16.
fn import_tail_rows(wings: usize) -> (usize, usize, Vec<String>, Vec<String>, Env) {
    let mut env = env();
    let mut ids = Vec::new();
    for wing in 0..wings { ids.extend(file(&mut env, &format!("wing-{wing:02}"), "notes", &texts(&format!("w{wing}"), 4))); }
    let mut report = None;
    let (calls, rows) = env.reads.measure(|| {
        report = Some(env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
            &["lexicon".into()], false, Some(16), NOW).unwrap());
    });
    let report = report.unwrap();
    let deferred = report.owed_signals.iter().filter(|o| o.reason == "deferredToDrain").map(|o| o.scope_id.clone()).collect();
    (calls, rows, report.lexicon_wings.clone(), deferred, env)
}

/// An import touching more wings than the inline limit reads the drawers of
/// the limit's wings only: the wings past it cost their sources' own rows
/// (the id lookup that finds their wing) and their room's topic read, and no
/// wing cohort read. The
/// deferred wings are owed and the drain builds them; a wing whose lexicon
/// is current is still rebuilt by an import, since its membership changed.
/// Twin of Swift `importTailReadsNoCohortForWingsPastItsLimit`.
#[test]
// slow: 16 inline wings and eight deferred wings exercise the fixed build limit, per-wing read cost and subsequent duty settlement.
fn import_tail_reads_no_cohort_for_wings_past_its_limit() {
    use genius_locus_kit::brain::duty_queue::DutyKind;
    let (calls_sixteen, rows_sixteen, built_sixteen, deferred_sixteen, _) = import_tail_rows(16);
    assert_eq!(built_sixteen.len(), 16);
    assert!(deferred_sixteen.is_empty());
    let (calls_twenty_four, rows_twenty_four, built, deferred, mut env) = import_tail_rows(24);
    assert_eq!(built.len(), 16, "exactly the limit is built inline");
    assert_eq!(deferred.len(), 8, "the rest are owed to the drain");
    // Each deferred wing adds its room's own read (the topic pass, four
    // rows, one query) and nothing else: the sources are found by one
    // batched id lookup whose queries do not grow with the wing count, and
    // no wing cohort is read.
    assert_eq!(calls_twenty_four - calls_sixteen, 8, "eight deferred wings add one room query each");
    assert_eq!(rows_twenty_four - rows_sixteen, 8 * (4 + 4), "each adds its four sources and its room's four rows");
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::WingLexicon, NOW).unwrap(), 8);
    let paid = env.coordinator.pay_duty_until_settled_with(&env.handle, DutyKind::WingLexicon, NOW, |_| {}).unwrap().units_paid;
    assert_eq!(paid, 8, "the drain builds every owed wing");
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::WingLexicon, NOW).unwrap(), 0);
}
