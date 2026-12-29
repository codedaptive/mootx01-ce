// codechi:test rit
//! The demotion is a move the lifecycle table admits.
//!
//! The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::demoted;
use locus_kit::frames::MutationKind;
use substrate_lib::row_state::{validate, BitmapFields};
use substrate_types::row_state::{RowStateError, RowVerb};
use substrate_types::RowState;

use super::support::{ACCEPTED, CONTESTED_RAW, MUTATE_NOW, add_accepted, demotion_events, fixture};

fn table_fields(bitmaps: (i64, i64, i64)) -> BitmapFields {
    BitmapFields { adjective: bitmaps.0 as u64, operational: bitmaps.1 as u64, provenance: bitmaps.2 as u64 }
}

#[test]
fn the_demotion_moves_the_state_along_the_tables_accepted_to_contested_edge_and_runs_the_gates_check() {
    // An accepted row at canonical trust (raw 3), elevated (16), private, with
    // bits above the access fields set.
    let accepted = RowState::Accepted as i64 | (16 << 6) | (3 << 18) | (1 << 40);
    let demoted_bits = demoted(accepted, 1 << 17, 7).unwrap();
    assert_eq!(demoted_bits & 63, CONTESTED_RAW);
    assert_eq!(demoted_bits & !63, accepted & !63, "only the state moves");
    assert_eq!(validate(RowState::Accepted, RowVerb::Contest, table_fields((demoted_bits, 1 << 17, 7))), Ok(RowState::Contested));
    // Secret (48) and public (32): the edge is legal, the combination is not,
    // so the demotion refuses as the gate does.
    let secret_public = RowState::Accepted as i64 | (48 << 6) | (32 << 12) | (3 << 18);
    assert!(matches!(demoted(secret_public, 0, 0), Err(RowStateError::ViolatesInvariant(_))));
}

#[test]
fn every_demotion_event_a_tightening_writes_is_a_move_the_lifecycle_table_admits() {
    for axis in ["sensitivity", "trust", "exportability"] {
        let f = fixture();
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
        if axis == "exportability" {
            f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
        }
        add_accepted(&f, ACCEPTED);
        let kind = match axis {
            "sensitivity" => MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted),
            "trust" => MutationKind::CorrectTrust(Trust::Derived),
            _ => MutationKind::CorrectExportability(AdjectiveExportability::Private),
        };
        f.estate.mutate_at(&f.source.id, kind, None, MUTATE_NOW).unwrap();
        let demotion = demotion_events(&f, ACCEPTED);
        assert_eq!(demotion.len(), 1, "{axis}");
        for event in demotion {
            let before = event.before_bitmaps.expect("a demotion records its before bitmaps");
            assert_eq!(RowState::from_raw((before.0 & 63) as u8), Some(RowState::Accepted));
            let written = RowState::from_raw((event.after_bitmaps.0 & 63) as u8);
            assert_eq!(validate(RowState::Accepted, RowVerb::Contest, table_fields(event.after_bitmaps)).ok(), written,
                "{axis}: the written state is the table's next state");
        }
    }
}
