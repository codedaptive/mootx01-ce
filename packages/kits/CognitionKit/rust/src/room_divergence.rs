//! Room-distribution divergence between two estates, given one room key per
//! drawer. Each side's keys are counted and normalized by that side's drawer
//! count over the sorted union of keys, then compared with NeuronKit `drift`.
//! The caller chooses the keys; this module applies no fallback for an
//! unresolved room.

use std::collections::{BTreeMap, BTreeSet};

use neuron_kit::{drift, DriftScore};

use crate::estate_divergence_recipe::EstateDivergence;

/// Divergence of `b_rooms` from `a_rooms`, one key per drawer. Either side
/// empty ⇒ zero divergence (nothing to compare); the counts are the slice
/// lengths either way.
pub(crate) fn room_divergence(a_rooms: &[String], b_rooms: &[String]) -> EstateDivergence {
    let (a_count, b_count) = (a_rooms.len(), b_rooms.len());
    if a_count == 0 || b_count == 0 {
        return EstateDivergence {
            divergence: DriftScore { jensen_shannon: 0.0, kl_divergence: 0.0 },
            a_count,
            b_count,
        };
    }
    let a = counts(a_rooms);
    let b = counts(b_rooms);
    let vocab: Vec<&str> = a.keys().chain(b.keys()).copied().collect::<BTreeSet<_>>().into_iter().collect();
    EstateDivergence {
        divergence: drift(&normalized(&vocab, &a, a_count), &normalized(&vocab, &b, b_count)),
        a_count,
        b_count,
    }
}

fn counts(rooms: &[String]) -> BTreeMap<&str, f64> {
    let mut m = BTreeMap::new();
    for r in rooms {
        *m.entry(r.as_str()).or_insert(0.0) += 1.0;
    }
    m
}

fn normalized(vocab: &[&str], counts: &BTreeMap<&str, f64>, total: usize) -> Vec<f32> {
    vocab
        .iter()
        .map(|k| (counts.get(k).copied().unwrap_or(0.0) / total as f64) as f32)
        .collect()
}

#[cfg(test)]
pub(crate) mod support;
#[cfg(test)]
mod tests;
