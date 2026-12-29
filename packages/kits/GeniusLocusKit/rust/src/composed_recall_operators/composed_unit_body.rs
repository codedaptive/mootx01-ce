// ComposedUnitBody: one hydrated unit, its member bodies and the member the budget cut.

use serde::{Deserialize, Serialize};

use super::{ComposedMemberBody, ComposedUnit};

/// One hydrated unit: the unit, the bodies of its members in member order up
/// to the unit's budget, and the member the budget cut.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedUnitBody {
    /// The unit as `pick` returned it (scores and `replaced_by` intact).
    pub unit: ComposedUnit,
    /// Member bodies, in member order, until the budget was spent. A member
    /// the frame withheld has no body here and spends no budget.
    pub bodies: Vec<ComposedMemberBody>,
    /// The first member whose body did not fit the remaining budget; `None`
    /// when every admitted member fit.
    #[serde(rename = "cutMemberID")]
    pub cut_member_id: Option<String>,
}
