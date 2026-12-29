// codechi:test rit
use aria_mcp::dream_runner::{pay_dream_duties, DreamDutyRefusal, DreamRunError};
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;
use substrate_types::hlc::HLCGenerator;

use crate::dream_refusal_support::{open_estate, NOW};

/// The instant, in epoch milliseconds, of this file's duty-debt reads. The
/// first census read seeds its audit cursor just before its instant, so the
/// reads sit before every write the test makes (the fixture's captures and
/// the passes' own stamps); a cursor ahead of a later write would hide it.
const DEBT_READ_AT_MS: i64 = 1_700_000_000_000;

#[test]
fn dream_refusal_pass() {
    let kinds = [DutyKind::SubjectBackfill, DutyKind::SpanEncode, DutyKind::ChestRebin,
        DutyKind::AnomalySweep, DutyKind::WingLexicon, DutyKind::RoomTopics];
    let cases = [
        ("exhausted stops the pass", Some(i32::MAX), Err(DreamRunError::DutyRefused(DreamDutyRefusal { kind: DutyKind::SpanEncode, error: GeniusLocusKitError::CounterExhausted }))),
        ("fresh clock pays", None, Ok(())),
    ];
    let mut failed = Vec::new();
    for (name, logical, expected) in cases {
        if std::panic::catch_unwind(|| {
            let (_dir, registry, _queue) = open_estate();
            let handle = registry.default.handle;
            let mut coord = registry.coord.lock().unwrap();
            coord.provision_encoder_batch(&handle, 1).unwrap();
            let before = coord.duty_debt_at(&handle, DutyKind::SpanEncode, DEBT_READ_AT_MS).unwrap();
            assert!(before > 0, "{name}: span debt");
            assert!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, DEBT_READ_AT_MS).unwrap() > 0, "{name}: later debt");
            let clock = match logical {
                Some(value) => HLCGenerator::with_state(1, i64::MAX, value),
                None => HLCGenerator::new(1),
            };
            coord.set_dreaming_hlc_for_testing(&handle, clock);
            drop(coord);
            assert_eq!(pay_dream_duties(&registry.coord, &handle, &kinds, NOW), expected, "{name}: pass");
            let coord = registry.coord.lock().unwrap();
            if logical.is_none() {
                assert_eq!(coord.duty_debt_at(&handle, DutyKind::SpanEncode, DEBT_READ_AT_MS).unwrap(), before - 1, "{name}: one span unit paid");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn dream_duties_closed_estate_stops_at_first_kind() {
    let (_dir, registry, _queue) = open_estate();
    let handle = registry.default.handle;
    let mut coord = registry.coord.lock().unwrap();
    coord.close(&handle).unwrap();
    drop(coord);
    assert_eq!(
        pay_dream_duties(&registry.coord, &handle, &[DutyKind::SpanEncode, DutyKind::AnomalySweep], NOW),
        Err(DreamRunError::EstateNotOpen { estate_uuid: handle.estate_uuid, step: "span encode" }),
    );
}

#[cfg(all(unix, feature = "native-classifier"))]
#[test]
fn dream_refusal_lattice() {
    use aria_mcp::dream_runner::{run_one_dreaming_cycle_with_after_open, set_dream_hlc_for_testing};
    use aria_mcp::estate_registry::EstateOpening;
    use crate::dream_refusal_support::open_filed_estate;

    if crate::reexec::run_in_child() {
        return;
    }
    let (dir, registry) = open_filed_estate();
    aria_mcp::runtime::mootai_install_test_support::write_lattice_config(dir.path());
    let handle = registry.default.handle;
    assert_eq!(aria_mcp::runtime::activate_lattice_scorer_from_settings(&registry.coord, &handle, Some(dir.path())), Ok(true));
    assert!(registry.coord.lock().unwrap().duty_debt_at(&handle, DutyKind::LatticeScore, DEBT_READ_AT_MS).unwrap() > 0,
        "the configured estate owes lattice scoring");
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
    drop(registry);
    set_dream_hlc_for_testing(HLCGenerator::with_state(1, i64::MAX, i32::MAX));
    assert_eq!(run_one_dreaming_cycle_with_after_open(&path, "dream-duty-refusal", EstateOpening::TRANSIENT,
        persistence_kit::EstateEncryptionConfig::plaintext(),
        1_800_000_000.0, "0f1e2d3c-4b5a-4697-8877-665544332211", || Ok(())).map(|_| ()),
        Err(DreamRunError::DutyRefused(DreamDutyRefusal { kind: DutyKind::LatticeScore, error: GeniusLocusKitError::CounterExhausted })));

}
