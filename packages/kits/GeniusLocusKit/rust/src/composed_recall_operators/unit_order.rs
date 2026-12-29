// UnitOrder: the unit time order_units orders by.

use serde::{Deserialize, Serialize};

/// The unit time `order_units` orders by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UnitOrder {
    /// The unit's earliest member event time.
    FirstTime,
    /// The unit's latest member event time.
    LastTime,
}
