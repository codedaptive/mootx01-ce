// codechi:test zit
use super::support::{env, file, texts, wing_id, NOW};

#[test]
fn import_tail_reports_an_over_budget_lexicon_wing_owed_and_succeeds() {
    let mut env = env();
    env.coordinator.set_wing_lexicon_budget_for_tests(8);
    // Nine admitted sources exceed the configured eight-document budget.
    let texts: Vec<String> = (0..9).map(|i| format!("ledger entry term{i} filed")).collect();
    let ids = file(&mut env, "archive", "ledger", &texts);
    let report = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, None, NOW).expect("the tail reports, it does not fail");
    let wing = wing_id(&env, "archive");
    assert!(!report.completed);
    assert_eq!(report.touched_wings, vec![wing.clone()]);
    assert!(report.lexicon_wings.is_empty());
    let owed: Vec<_> = report.owed_signals.iter().map(|o| (o.scope_id.as_str(), o.lane.as_str(), o.reason.as_str())).collect();
    assert!(owed.contains(&(wing.as_str(), "lexicon", "budgetExceeded")), "{owed:?}");
}

/// An import tail builds at most `lexicon_build_limit` wing lexicons and
/// reports every other touched wing owed as `deferredToDrain`; the duty drain
/// then pays each owed wing and leaves no debt. Twin of Swift
/// `importTailDefersLexiconsPastItsLimitAndTheDrainPaysThem`.
#[test]
fn import_tail_defers_lexicons_past_its_limit_and_the_drain_pays_them() {
    use genius_locus_kit::brain::duty_queue::DutyKind;
    let mut env = env();
    let mut ids = Vec::new();
    for wing in 0..6 { ids.extend(file(&mut env, &format!("wing-{wing}"), "notes", &texts(&format!("w{wing}"), 4))); }
    let report = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, Some(2), NOW).unwrap();
    assert_eq!(report.touched_wings.len(), 6);
    assert_eq!(report.lexicon_wings.len(), 2, "only the limit is built inline");
    let deferred: Vec<_> = report.owed_signals.iter()
        .filter(|o| o.lane == "lexicon" && o.reason == "deferredToDrain").map(|o| o.scope_id.clone()).collect();
    assert_eq!(deferred.len(), 4);
    assert!(!report.completed);
    assert!(deferred.iter().all(|wing| !report.lexicon_wings.contains(wing)));
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::WingLexicon, NOW).unwrap(), 4,
        "the census counts exactly the deferred wings");

    let mut batches = 0usize;
    let paid = env.coordinator.pay_duty_until_settled_with(&env.handle, DutyKind::WingLexicon, NOW, |_| {
        batches += 1;
        assert!(batches <= 10, "the settle loop does not end");
    }).unwrap().units_paid;
    assert_eq!(paid, 4, "the drain builds every deferred wing");
    assert_eq!(env.coordinator.duty_debt_at(&env.handle, DutyKind::WingLexicon, NOW).unwrap(), 0);
    for wing in &report.touched_wings {
        let read = env.coordinator.query_wing_lexicon(&env.handle, wing, "note", 8).unwrap();
        assert_eq!(read.read_receipt.availability, "available", "wing {wing} has a published lexicon");
    }
}
