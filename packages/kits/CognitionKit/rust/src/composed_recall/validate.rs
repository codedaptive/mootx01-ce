//! The composed-recall configuration check.

use std::collections::HashSet;

use genius_locus_kit::composed_recall_operators::{ScoreSignal, UnitThreshold};

use crate::error::RecipeError;

use super::refuse::refuse;
use super::{ComposedRecallConfig, GatherSource};

// MARK: - Validation

/// Refuse a configuration the executor cannot run as written. Every rule
/// here is checked before any estate read.
pub fn validate(config: &ComposedRecallConfig, as_of: Option<i64>) -> Result<(), RecipeError> {
    if config.gather.is_empty() {
        return Err(refuse("gather", "names no source; at least one is required"));
    }
    for (index, source) in config.gather.iter().enumerate() {
        match source {
            GatherSource::Search { door, limit, .. } => {
                if door.is_empty() {
                    return Err(refuse(format!("gather[{index}].search.door"), "is empty"));
                }
                if *limit < 1 {
                    return Err(refuse(format!("gather[{index}].search.limit"), format!("must be at least 1, got {limit}")));
                }
            }
            GatherSource::Chain { anchor_ids, kinds, depth, .. } => {
                if anchor_ids.is_empty() {
                    return Err(refuse(format!("gather[{index}].chain.anchorIDs"), "is empty"));
                }
                if kinds.is_empty() {
                    return Err(refuse(format!("gather[{index}].chain.kinds"), "is empty"));
                }
                if *depth < 1 {
                    return Err(refuse(format!("gather[{index}].chain.depth"), format!("must be at least 1, got {depth}")));
                }
            }
        }
    }
    let mut requested: HashSet<ScoreSignal> = HashSet::new();
    for &signal in &config.select.score {
        if !requested.insert(signal) {
            return Err(refuse("select.score", format!("names `{}` more than once", signal.name())));
        }
    }
    for op in &config.select.thresholds {
        match *op {
            UnitThreshold::Floor { signal, .. } | UnitThreshold::TopN { signal, .. } | UnitThreshold::TopBand { signal, .. } => {
                if !requested.contains(&signal) {
                    return Err(refuse(
                        "select.thresholds",
                        format!("reads the `{}` column, which select.score does not request", signal.name()),
                    ));
                }
            }
            UnitThreshold::TimeWindow { .. } => {
                if as_of.is_none() {
                    return Err(refuse("select.thresholds", "a time-window threshold needs an as_of"));
                }
            }
            UnitThreshold::LastUnits { .. } => {}
        }
    }
    if config.limit < 1 {
        return Err(refuse("limit", format!("must be at least 1, got {}", config.limit)));
    }
    if config.unit_budget_chars < 1 {
        return Err(refuse("unitBudgetChars", format!("must be at least 1, got {}", config.unit_budget_chars)));
    }
    Ok(())
}
