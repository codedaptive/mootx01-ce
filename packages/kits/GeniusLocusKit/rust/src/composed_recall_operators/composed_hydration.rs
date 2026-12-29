// ComposedHydration: the hydrated units and the count the sensitivity ceiling withheld.

use serde::{Deserialize, Serialize};

use super::ComposedUnitBody;

/// The hydrated units and the count of member rows the frame's sensitivity
/// ceiling withheld.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedHydration {
    /// The units, in the order given.
    pub units: Vec<ComposedUnitBody>,
    /// Member rows withheld by the frame's default sensitivity ceiling.
    pub withheld: usize,
}
