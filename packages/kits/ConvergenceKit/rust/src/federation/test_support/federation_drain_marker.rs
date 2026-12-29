//! `FederationDrainMarker`: the marker row `wait_for_observer_drain` writes
//! into one push-eligible table.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

/// One marker row the wait writes into a push-eligible table.
///
/// The row must be a change the table's outbound path ships: not withheld by
/// the outbound authoriser, not storm-killed by column projection, and not
/// fenced. Its primary key must be a UUID (`TypedValue::Uuid` or UUID text)
/// that nothing else uses during the wait: use a new `Uuid`.
#[derive(Debug, Clone)]
pub struct FederationDrainMarker {
    /// The manifest table the marker is written to.
    pub table: String,
    /// The table's primary-key column.
    pub primary_key_column: String,
    /// The full row upserted on `primary_key_column`.
    pub row: BTreeMap<String, TypedValue>,
}

impl FederationDrainMarker {
    /// A marker writing `row` into `table`, keyed by `primary_key_column`.
    pub fn new(
        table: impl Into<String>,
        primary_key_column: impl Into<String>,
        row: BTreeMap<String, TypedValue>,
    ) -> Self {
        FederationDrainMarker {
            table: table.into(),
            primary_key_column: primary_key_column.into(),
            row,
        }
    }
}
