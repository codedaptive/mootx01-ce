// codechi:test rit
use aria_mcp::dream_runner::{
    run_one_dreaming_cycle_with_after_open, set_dream_hlc_for_testing,
    set_dream_reader_fault_for_testing, take_dream_steps_for_testing, DreamRunError,
};
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::VerbDispatchError;
use neuron_kit::rem_cycle_table::RemCycleKind;
use substrate_types::hlc::HLCGenerator;

use crate::dream_refusal_support::open_filed_estate;

#[test]
fn dream_rem_reader_errors() {
    let cases: [(&str, RemCycleKind, VerbDispatchError, Result<(), DreamRunError>, &[&str]); 3] = [
        (
            "theta closed",
            RemCycleKind::Theta,
            VerbDispatchError::EstateNotOpen { estate_uuid: [7; 16] },
            Err(DreamRunError::EstateNotOpen { estate_uuid: [7; 16], step: "dreaming cycle" }),
            &["after open", "dreaming cycle"],
        ),
        (
            "omega closed",
            RemCycleKind::Omega,
            VerbDispatchError::EstateNotOpen { estate_uuid: [7; 16] },
            Err(DreamRunError::EstateNotOpen { estate_uuid: [7; 16], step: "dreaming cycle" }),
            &["after open", "dreaming cycle"],
        ),
        (
            "theta quiesced",
            RemCycleKind::Theta,
            VerbDispatchError::EstateQuiesced { estate_uuid: [7; 16] },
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
    ];
    let mut failed = Vec::new();
    for (name, cycle, fault, expected, steps) in cases {
        if std::panic::catch_unwind(|| {
            let (dir, registry) = open_filed_estate();
            let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
            drop(registry);
            let reopened = EstateRegistry::new_sqlite_with(
                &path, "dream-duty-refusal", EstateOpening::TRANSIENT,
                persistence_kit::EstateEncryptionConfig::plaintext(),
            ).unwrap();
            drop(reopened);
            set_dream_hlc_for_testing(HLCGenerator::new(1));
            take_dream_steps_for_testing();
            set_dream_reader_fault_for_testing(cycle, fault);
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
