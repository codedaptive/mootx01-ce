// codechi:test zit
//! The full atom pin against atoms-fixture-v22.json.

use super::support::{find_original_for_drawer, load_atoms_fixture};

use context_distill_lib::atoms::intent_atoms;
use serde_json::Value;

// ---------------------------------------------------------------------------
// Full pin against atoms-fixture-v22.json
// ---------------------------------------------------------------------------

#[test]
fn atoms_fixture_pin() {
    let fixture = load_atoms_fixture();

    for entry in &fixture {
        let drawer_id = entry["drawer_id"].as_str().unwrap_or("?");
        let shape_primary = entry["shape_primary"].as_str().unwrap_or("?");

        // Find the matching oracle row to get the original text.
        // The fixture was generated from the oracle rows so we load it from
        // the vector beds.
        let original = find_original_for_drawer(drawer_id);

        let result = intent_atoms(&original);

        // Compare atom count.
        let expected_atoms = entry["atoms"].as_array().expect("atoms array");
        if result.atoms.len() != expected_atoms.len() {
            panic!(
                "drawer={} primary={}: atom count mismatch: got {} expected {}",
                &drawer_id[..8], shape_primary, result.atoms.len(), expected_atoms.len()
            );
        }

        // Compare each atom field-by-field.
        for (ai, (got, exp)) in result.atoms.iter().zip(expected_atoms.iter()).enumerate() {
            let exp_start = exp["start"].as_u64().expect("start") as usize;
            let exp_end = exp["end"].as_u64().expect("end") as usize;
            let exp_kind = exp["kind"].as_str().expect("kind");
            let exp_speaker: Option<String> = match &exp["speaker"] {
                Value::Null => None,
                Value::String(s) => Some(s.clone()),
                _ => None,
            };
            let exp_hard = exp["hard_required"].as_bool().expect("hard_required");

            if got.start != exp_start || got.end != exp_end {
                panic!(
                    "drawer={} atom[{ai}]: span mismatch: got [{},{}] expected [{},{}] kind={}",
                    &drawer_id[..8], got.start, got.end, exp_start, exp_end, exp_kind
                );
            }
            if got.kind != exp_kind {
                panic!(
                    "drawer={} atom[{ai}]: kind mismatch: got {:?} expected {:?}",
                    &drawer_id[..8], got.kind, exp_kind
                );
            }
            if got.speaker != exp_speaker {
                panic!(
                    "drawer={} atom[{ai}]: speaker mismatch: got {:?} expected {:?}",
                    &drawer_id[..8], got.speaker, exp_speaker
                );
            }
            if got.hard_required != exp_hard {
                panic!(
                    "drawer={} atom[{ai}]: hard_required mismatch: got {} expected {}",
                    &drawer_id[..8], got.hard_required, exp_hard
                );
            }
        }
    }
}
