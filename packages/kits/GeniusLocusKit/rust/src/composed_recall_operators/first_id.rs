// first_id: the first member id of a unit, shared by the unit orderings.

use super::ComposedUnit;

/// The first member id of a unit, `""` for an empty unit.
pub(super) fn first_id(unit: &ComposedUnit) -> &str {
    unit.members.first().map(|m| m.id.as_str()).unwrap_or("")
}
