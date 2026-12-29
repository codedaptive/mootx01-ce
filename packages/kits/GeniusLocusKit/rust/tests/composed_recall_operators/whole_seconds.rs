// The fixture's `operators.whole_seconds` shapes and builders: cases whose
// event times are epoch milliseconds that the operators compare as whole seconds.

use genius_locus_kit::composed_recall_operators::{ComposedRow, ComposedUnit, SplitRule, UnitOrder, UnitThreshold};
use serde::Deserialize;

/// A `whole_seconds` row: its event time in epoch milliseconds.
#[derive(Deserialize)]
pub(super) struct WholeSecondsRow {
    pub(super) id: String,
    pub(super) event_time_ms: i64,
}

impl WholeSecondsRow {
    /// The composed row, its event time floored to whole epoch seconds toward
    /// minus infinity, the conversion composed recall makes from milliseconds.
    pub(super) fn row(&self) -> ComposedRow {
        let place = "whole-seconds".to_string();
        ComposedRow { id: self.id.clone(), event_time: self.event_time_ms.div_euclid(1000), wing: place.clone(), room: place }
    }
}

pub(super) fn whole_seconds_rows(rows: &[WholeSecondsRow]) -> Vec<ComposedRow> {
    rows.iter().map(WholeSecondsRow::row).collect()
}

pub(super) fn whole_seconds_unit(rows: &[WholeSecondsRow]) -> ComposedUnit {
    ComposedUnit::new(whole_seconds_rows(rows))
}

/// Each unit's member ids, in order.
pub(super) fn member_ids(units: &[ComposedUnit]) -> Vec<Vec<String>> {
    units.iter().map(|u| u.members.iter().map(|m| m.id.clone()).collect()).collect()
}

#[derive(Deserialize)]
pub(super) struct WholeSecondsSplitCase {
    pub(super) name: String,
    pub(super) rows: Vec<WholeSecondsRow>,
    pub(super) rule: SplitRule,
    pub(super) expected: Vec<Vec<String>>,
}

/// An event-time order case; the key is always `eventTime`.
#[derive(Deserialize)]
pub(super) struct WholeSecondsOrderCase {
    pub(super) name: String,
    pub(super) rows: Vec<WholeSecondsRow>,
    pub(super) newest_first: bool,
    pub(super) expected: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct WholeSecondsOrderUnitsCase {
    pub(super) name: String,
    pub(super) units: Vec<Vec<WholeSecondsRow>>,
    pub(super) by: UnitOrder,
    pub(super) newest_first: bool,
    pub(super) expected: Vec<Vec<String>>,
}

#[derive(Deserialize)]
pub(super) struct WholeSecondsThresholdCase {
    pub(super) name: String,
    pub(super) units: Vec<Vec<WholeSecondsRow>>,
    pub(super) ops: Vec<UnitThreshold>,
    pub(super) as_of_ms: Option<i64>,
    pub(super) expected: Vec<usize>,
}

/// Cases whose event times are epoch milliseconds that the operators compare
/// as whole seconds.
#[derive(Deserialize)]
pub(super) struct WholeSeconds {
    pub(super) split: Vec<WholeSecondsSplitCase>,
    pub(super) order: Vec<WholeSecondsOrderCase>,
    pub(super) order_units: Vec<WholeSecondsOrderUnitsCase>,
    pub(super) threshold: Vec<WholeSecondsThresholdCase>,
}
