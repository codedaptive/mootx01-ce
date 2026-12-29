//! Parity checks for Guardian adjective pairs and threshold values.

use std::collections::HashSet;
use locus_kit::adjectives::State;

mod basis_pairs;
mod drawer_pairs;
mod threshold_pairs;

fn basis_legal_values(label: &str) -> Option<HashSet<i64>> {
    substrate_lib::audit_gate::basis()
        .into_iter()
        .find(|slot| slot.label == label)
        .map(|slot| slot.legal_values)
        .filter(|values| !values.is_empty())
}

fn state_raws() -> HashSet<i64> {
    [
        State::Active as i64,
        State::Pending as i64,
        State::Contested as i64,
        State::Accepted as i64,
        State::Superseded as i64,
        State::Decayed as i64,
        State::Withdrawn as i64,
        State::Expired as i64,
        State::Rejected as i64,
        State::Tombstoned as i64,
    ].into_iter().collect()
}

fn sorted(values: &HashSet<i64>) -> Vec<i64> {
    let mut values: Vec<_> = values.iter().copied().collect();
    values.sort_unstable();
    values
}
