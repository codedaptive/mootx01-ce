// codechi:test rit
use aria_mcp::dream_runner::{
    run_one_dreaming_cycle_with_after_open, set_dream_hlc_for_testing, take_dream_steps_for_testing,
    DreamDutyRefusal, DreamRunError,
};
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;
use substrate_types::hlc::HLCGenerator;

use crate::dream_refusal_support::open_filed_estate;

/// The instant, in epoch milliseconds, of this file's duty-debt reads. The
/// first census read seeds its audit cursor just before its instant, so the
/// reads sit before every write the test makes (the fixture's captures and
/// the passes' own stamps); a cursor ahead of a later write would hide it.
const DEBT_READ_AT_MS: i64 = 1_700_000_000_000;

#[test]
fn dream_pass_order() {
    let cases: [(&str, bool, Result<(), DreamRunError>, &[&str]); 2] = [
        (
            "fresh clock",
            false,
            Ok(()),
            &[
                "after open",
                "dreaming cycle",
                "fact-extraction preference read",
                "lattice score",
                "subject backfill",
                "chest re-bin",
                "anomaly sweep",
                "wing-lexicon",
                "room-topics",
                "span encode",
            ],
        ),
        (
            "exhausted clock",
            true,
            Err(DreamRunError::DutyRefused(DreamDutyRefusal {
                kind: DutyKind::AnomalySweep,
                error: GeniusLocusKitError::CounterExhausted,
            })),
            &[
                "after open",
                "dreaming cycle",
                "fact-extraction preference read",
                "lattice score",
                "subject backfill",
                "chest re-bin",
                "anomaly sweep",
            ],
        ),
    ];
    let mut failed = Vec::new();
    for (name, exhausted, expected, steps) in cases {
        if std::panic::catch_unwind(|| {
            let (dir, registry) = open_filed_estate();
            let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
            drop(registry);
            let reopened = EstateRegistry::new_sqlite_with(
                &path, "dream-duty-refusal", EstateOpening::TRANSIENT,
                persistence_kit::EstateEncryptionConfig::plaintext(),
            ).unwrap();
            let coord = reopened.coord.lock().unwrap();
            let handle = &reopened.default.handle;
            assert_eq!(coord.duty_debt_at(handle, DutyKind::SubjectBackfill, DEBT_READ_AT_MS).unwrap(), 0, "{name}: subject debt");
            assert_eq!(coord.duty_debt_at(handle, DutyKind::ChestRebin, DEBT_READ_AT_MS).unwrap(), 0, "{name}: chest debt");
            assert!(coord.duty_debt_at(handle, DutyKind::AnomalySweep, DEBT_READ_AT_MS).unwrap() > 0, "{name}: anomaly debt");
            drop(coord);
            drop(reopened);
            set_dream_hlc_for_testing(if exhausted {
                HLCGenerator::with_state(1, i64::MAX, i32::MAX)
            } else {
                HLCGenerator::new(1)
            });
            take_dream_steps_for_testing();
            let result = run_one_dreaming_cycle_with_after_open(
                &path, "dream-duty-refusal", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext(),
                1_800_000_000.0,
                "0f1e2d3c-4b5a-4697-8877-665544332211", || Ok(()),
            ).map(|_| ());
            assert_eq!(result, expected, "{name}: cycle result");
            assert_eq!(take_dream_steps_for_testing(), steps, "{name}: steps");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
