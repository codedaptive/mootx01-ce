use genius_locus_kit::brain::duty_queue::DutyRetrainOutcome;

use mootx01_cli::commands::ssc_facts_convergence::{BASIS_RETRAIN, FACTS_PASS, KEYWORD_REINDEX, STEP};
use mootx01_cli::commands::ssc_facts_outcome::SscFactsOutcome;

use crate::ssc_facts_convergence_support::{kw, report, script, set, FactsRecorder, Script, GAINED_3, NONE_GAINED, RESUME};

#[test]
fn ledger_item_names() {
    assert_eq!([STEP, FACTS_PASS, KEYWORD_REINDEX, BASIS_RETRAIN], ["ssc-facts-backfill", "facts-pass", "keyword-reindex", "basis-retrain"]);
}

#[test]
fn nothing_owed_and_no_writes() {
    let fake = FactsRecorder::new(&[], Script { facts: Some("facts"), reindex: Some("reindex"), gate: Some("gate"),
        owed: Ok(true), retrain: Some("retrain"), ..script() });
    assert_eq!(fake.run(), Ok(SscFactsOutcome { written: 0, keywords: None, retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None }));
    assert_eq!(fake.log(), ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass", "facts",
        "clear ssc-facts-backfill", "  ✓ ssc facts: every drawer already carries its facts"]);
}

#[test]
fn written_facts_reindex_without_retrain_when_gate_false() {
    let fake = FactsRecorder::new(&[], Script { batches: vec![2, 1], written: Ok(3), reindex: Some("reindex"),
        keywords: Ok(kw(7, 0)), gate: Some("gate"), retrain: Some("retrain"), ..script() });
    assert_eq!(fake.run(), Ok(SscFactsOutcome { written: 3, keywords: kw(7, 0), retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None }));
    assert_eq!(fake.log(), ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass",
        "  … ssc facts: 2 drawer(s) written so far", "  … ssc facts: 3 drawer(s) written so far",
        "record ssc-facts-backfill keyword-reindex", GAINED_3,
        "reindex", "  ✓ ssc facts: 3 drawer(s) written; keyword documents rebuilt for 7 drawer(s)",
        "gate", "clear ssc-facts-backfill"]);
}

#[test]
fn written_facts_reindex_and_retrain_when_gate_true() {
    let fake = FactsRecorder::new(&[], Script { written: Ok(3), reindex: Some("reindex"), keywords: Ok(kw(7, 0)),
        gate: Some("gate"), owed: Ok(true), retrain: Some("retrain"),
        reports: vec![report("training", 0, 10), report("publishing", 11, 11)], ..script() });
    assert_eq!(fake.run(), Ok(SscFactsOutcome { written: 3, keywords: kw(7, 0), retrain_outcome: DutyRetrainOutcome::Completed, documents: Some(11) }));
    assert_eq!(fake.log(), ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass",
        "record ssc-facts-backfill keyword-reindex", GAINED_3,
        "reindex", "  ✓ ssc facts: 3 drawer(s) written; keyword documents rebuilt for 7 drawer(s)",
        "gate", "record ssc-facts-backfill basis-retrain",
        "  … ssc facts: the corpus basis is owed a retrain (CorpusKit B-25); retraining it", "retrain",
        "  … ssc facts retrain: training lsa-v1 \u{2014} 0/10", "  … ssc facts retrain: publishing lsa-v1 \u{2014} 11/11",
        "clear ssc-facts-backfill", "  ✓ ssc facts: basis retrained over 11 document(s)"]);
}

#[test]
fn resumes_keyword_reindex_without_writes() {
    let fake = FactsRecorder::new(&["keyword-reindex"], Script { reindex: Some("reindex"), keywords: Ok(kw(4, 0)),
        gate: Some("gate"), retrain: Some("retrain"), ..script() });
    assert_eq!(fake.run(), Ok(SscFactsOutcome { written: 0, keywords: kw(4, 0), retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None }));
    assert_eq!(fake.log(), ["owed ssc-facts-backfill", RESUME,
        "record ssc-facts-backfill facts-pass,keyword-reindex", "record ssc-facts-backfill keyword-reindex", NONE_GAINED,
        "reindex", "  ✓ ssc facts: 0 drawer(s) written; keyword documents rebuilt for 4 drawer(s)",
        "gate", "clear ssc-facts-backfill"]);
}

#[test]
fn resumed_retrain_debt() {
    let rows = [
        (DutyRetrainOutcome::Completed, set(&[]), vec!["clear ssc-facts-backfill", "  ✓ ssc facts: basis retrained"]),
        (DutyRetrainOutcome::Degraded, set(&["basis-retrain"]), vec!["  ⚠ ssc facts: basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed"]),
        (DutyRetrainOutcome::NoRetrainRan, set(&["basis-retrain"]), vec![]),
    ];
    for (retrain_outcome, remaining, lines) in rows {
        let fake = FactsRecorder::new(&["basis-retrain"], Script { reindex: Some("reindex"), gate: Some("gate"),
            retrain: Some("retrain"), retrain_outcome: Ok(retrain_outcome), ..script() });
        assert_eq!(fake.run(), Ok(SscFactsOutcome { written: 0, keywords: None, retrain_outcome, documents: None }));
        assert_eq!(fake.remaining(), remaining, "row: {retrain_outcome:?}");
        let mut expected = vec!["owed ssc-facts-backfill", RESUME,
            "record ssc-facts-backfill basis-retrain,facts-pass", "record ssc-facts-backfill basis-retrain",
            "  … ssc facts: resuming the basis retrain an earlier upgrade started", "retrain"];
        expected.extend(lines);
        assert_eq!(fake.log(), expected, "row: {retrain_outcome:?}");
    }
}

#[test]
fn interruption_leaves_debt_and_next_run_pays_it() {
    let rows = [("facts", &["facts-pass"]), ("reindex", &["keyword-reindex"]), ("retrain", &["basis-retrain"])];
    for (failure, left) in rows {
        let error = format!("{failure} failure");
        let fail = |at: &str| if at == failure { Err(error.clone()) } else { Ok(()) };
        let fake = FactsRecorder::new(&[], Script { written: fail("facts").map(|()| 3), reindex: Some("reindex first"),
            keywords: fail("reindex").map(|()| kw(3, 0)), owed: Ok(true), retrain_outcome: Err(error.clone()), ..script() });
        assert_eq!(fake.run(), Err(error.clone()), "row: {failure}");
        assert_eq!(fake.remaining(), set(left), "row: {failure}");
        let resumed = fake.with(Script { reindex: Some("reindex resumed"), keywords: Ok(kw(3, 0)),
            gate: Some("gate resumed"), retrain: Some("retrain resumed"), ..script() });
        let result = resumed.run().unwrap();
        assert!(fake.remaining().is_empty(), "row: {failure}");
        assert_eq!(result.retrain_outcome, if failure == "retrain" {
            DutyRetrainOutcome::Completed
        } else {
            DutyRetrainOutcome::NoRetrainRan
        }, "row: {failure}");
        let log = fake.log();
        let paid = if failure == "retrain" { "retrain resumed" } else { "reindex resumed" };
        assert!(log.iter().any(|line| line == paid), "row: {failure}: {log:?}");
        if failure == "retrain" {
            assert!(!log.iter().any(|line| line == "gate resumed" || line == "reindex resumed"), "row: {failure}: {log:?}");
        }
    }
}

#[test]
fn unreadable_debt_conservatively_reindexes() {
    let fake = FactsRecorder::new(&[], Script { reindex: Some("reindex"), keywords: Ok(kw(2, 0)), gate: Some("gate"),
        retrain: Some("retrain"), ..script() });
    fake.state.lock().unwrap().fail_read = true;
    assert_eq!(fake.run(), Ok(SscFactsOutcome { written: 0, keywords: kw(2, 0), retrain_outcome: DutyRetrainOutcome::NoRetrainRan, documents: None }));
    assert_eq!(fake.log(), ["owed ssc-facts-backfill",
        "  ⚠ ssc facts: the upgrade debt record could not be read (read failure); treating the keyword reindex as owed", RESUME,
        "record ssc-facts-backfill facts-pass,keyword-reindex", "record ssc-facts-backfill keyword-reindex", NONE_GAINED,
        "reindex", "  ✓ ssc facts: 0 drawer(s) written; keyword documents rebuilt for 2 drawer(s)", "gate", "clear ssc-facts-backfill"]);
}

#[test]
fn keyword_report_lines() {
    let rows = [
        ("missing", kw(2, 1), "  ✓ ssc facts: 3 drawer(s) written; keyword documents rebuilt for 2 drawer(s), 1 indexed id(s) had no source"),
        ("no index", None, "  ✓ ssc facts: 3 drawer(s) written; this estate has no keyword index"),
    ];
    for (row, keywords, line) in rows {
        let fake = FactsRecorder::new(&[], Script { written: Ok(3), keywords: Ok(keywords), retrain: Some("retrain"), ..script() });
        assert_eq!(fake.run().map(|outcome| outcome.keywords), Ok(keywords), "row: {row}");
        assert_eq!(fake.log(), ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass",
            "record ssc-facts-backfill keyword-reindex", GAINED_3, line, "clear ssc-facts-backfill"], "row: {row}");
    }
}

#[test]
fn recording_failure_prevents_work() {
    let fake = FactsRecorder::new(&[], Script { facts: Some("facts"), reindex: Some("reindex"), gate: Some("gate"),
        retrain: Some("retrain"), ..script() });
    fake.state.lock().unwrap().fail_record = true;
    assert_eq!(fake.run(), Err("record failure".to_owned()));
    assert_eq!(fake.log(), ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass"]);
}
