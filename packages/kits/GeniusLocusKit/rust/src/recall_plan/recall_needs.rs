// RecallNeeds: the needs table of one technique, or the union of several.

use std::collections::{BTreeMap, BTreeSet};

use super::{BodyRows, CrossScope, RecallSignal};

/// The needs table of one technique, or the union of several.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecallNeeds {
    /// Lanes that run and propose candidates.
    pub propose: BTreeSet<RecallSignal>,
    /// Proposal depth per proposing lane.
    pub depth: BTreeMap<RecallSignal, usize>,
    /// Columns filled for every pool row (`Locus`: the frame scan run for a
    /// named scope under a question, proposing nothing).
    pub fill: BTreeSet<RecallSignal>,
    pub cross_scope: CrossScope,
    pub bodies: BodyRows,
    /// The developer signal log is armed.
    pub log: bool,
}

impl RecallNeeds {
    /// The union of two tables: set union per use, the larger depth per lane,
    /// the wider cross scope, either log.
    pub fn union(&self, other: &RecallNeeds) -> RecallNeeds {
        let mut depth = self.depth.clone();
        for (signal, d) in &other.depth {
            let entry = depth.entry(*signal).or_insert(0);
            *entry = (*entry).max(*d);
        }
        RecallNeeds {
            propose: self.propose.union(&other.propose).copied().collect(),
            depth,
            fill: self.fill.union(&other.fill).copied().collect(),
            cross_scope: self.cross_scope.max(other.cross_scope),
            bodies: self.bodies.union(other.bodies),
            log: self.log || other.log,
        }
    }

    /// The cells this table needs that `cached` does not hold.
    pub fn minus(&self, cached: &RecallNeeds) -> RecallNeeds {
        RecallNeeds {
            propose: self.propose.difference(&cached.propose).copied().collect(),
            depth: self.depth.iter()
                .filter(|(s, d)| **d > cached.depth.get(*s).copied().unwrap_or(0))
                .map(|(s, d)| (*s, *d)).collect(),
            fill: self.fill.difference(&cached.fill).copied().collect(),
            cross_scope: if self.cross_scope > cached.cross_scope { self.cross_scope } else { CrossScope::Off },
            bodies: self.bodies.subtracting(cached.bodies),
            log: self.log && !cached.log,
        }
    }

    /// Whether no cell is on.
    pub fn is_empty(&self) -> bool { *self == RecallNeeds::default() }
}
