// EstateCoordinator::hydrate_units: the returned units' bodies, under a character budget.

use std::collections::HashMap;

use locus_kit::filter::{HydrationLevel, RecallFrame};

use crate::composed_recall_operators::{self as ops, ComposedHydration, ComposedUnit};
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

use super::ids::member_ids;

impl EstateCoordinator {
    /// The returned units' bodies: one counted hydration
    /// (`hydrate_with_sensitivity_count`, `Full`) of every member under
    /// `frame` (its `limit` cleared, so the gate never drops a member for a
    /// page size), then each unit's members in order until `budget_chars`
    /// (Unicode scalars) is spent; the member that did not fit is reported as
    /// the unit's cut member. `withheld` is the frame's sensitivity-only
    /// exclusion count over the members.
    pub fn hydrate_units(
        &self,
        handle: &EstateHandle,
        units: &[ComposedUnit],
        frame: &RecallFrame,
        budget_chars: usize,
    ) -> Result<ComposedHydration, VerbDispatchError> {
        let ids = member_ids(units);
        let mut bodies: HashMap<String, String> = HashMap::new();
        let mut withheld = 0usize;
        if ids.is_empty() {
            self.estate_for_verb(handle)?;
        } else {
            let mut frame = frame.clone();
            frame.limit = None;
            frame.hydration_level = HydrationLevel::Full;
            let result = self.hydrate_with_sensitivity_count(handle, &ids, &frame)?;
            for drawer in result.drawers {
                bodies.entry(drawer.id.to_lowercase()).or_insert(drawer.content);
            }
            withheld = result.withheld_by_sensitivity;
        }
        Ok(ComposedHydration {
            units: units.iter().map(|u| ops::budgeted(u, &bodies, budget_chars)).collect(),
            withheld,
        })
    }
}
