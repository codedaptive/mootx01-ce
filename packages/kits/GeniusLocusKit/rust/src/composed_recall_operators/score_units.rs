// score_units: writes one aggregated score column on every unit.

use std::collections::HashMap;

use super::{ComposedUnit, ScoreAggregate, ScoreSignal};

/// Write the `signal` column on every unit: each member's value from
/// `member_scores` (keyed by drawer id; a member absent from it scores 0),
/// aggregated by `aggregate` in member order. Keys compare
/// case-insensitively; two keys that differ only by case take the greater
/// value. The units keep their order and every other column.
pub fn score_units(
    units: &[ComposedUnit],
    signal: ScoreSignal,
    member_scores: &HashMap<String, f64>,
    aggregate: ScoreAggregate,
) -> Vec<ComposedUnit> {
    let mut lowered: HashMap<String, f64> = HashMap::new();
    for (id, &value) in member_scores {
        let entry = lowered.entry(id.to_lowercase()).or_insert(f64::NEG_INFINITY);
        *entry = entry.max(value);
    }
    units
        .iter()
        .map(|unit| {
            let mut unit = unit.clone();
            let values: Vec<f64> =
                unit.members.iter().map(|m| lowered.get(&m.id.to_lowercase()).copied().unwrap_or(0.0)).collect();
            let score = match aggregate {
                ScoreAggregate::Max => values.iter().copied().fold(None, |acc: Option<f64>, v| {
                    Some(match acc {
                        Some(a) if a >= v => a,
                        _ => v,
                    })
                })
                .unwrap_or(0.0),
                ScoreAggregate::Sum => values.iter().fold(0.0, |acc, v| acc + v),
                ScoreAggregate::Mean => {
                    if values.is_empty() {
                        0.0
                    } else {
                        values.iter().fold(0.0, |acc, v| acc + v) / values.len() as f64
                    }
                }
            };
            unit.scores.insert(signal.name().to_string(), score);
            unit
        })
        .collect()
}
