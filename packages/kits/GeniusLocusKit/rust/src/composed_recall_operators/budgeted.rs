// budgeted: lays one unit's admitted bodies into a character budget.

use std::collections::HashMap;

use super::{ComposedMemberBody, ComposedUnit, ComposedUnitBody};

/// Lay one unit's admitted bodies into `budget_chars`: members in order, each
/// body taken whole while it fits the remaining budget; the first that does
/// not fit is the cut member and ends the unit. Length is in Unicode scalars
/// (`chars().count()`). A member absent from `bodies` (withheld or not loaded) spends
/// nothing. `bodies` is keyed by lowercased drawer id.
pub(crate) fn budgeted(unit: &ComposedUnit, bodies: &HashMap<String, String>, budget_chars: usize) -> ComposedUnitBody {
    let mut spent = 0usize;
    let mut kept: Vec<ComposedMemberBody> = Vec::new();
    for member in &unit.members {
        let Some(content) = bodies.get(&member.id.to_lowercase()) else { continue };
        let length = content.chars().count();
        if spent + length > budget_chars {
            return ComposedUnitBody { unit: unit.clone(), bodies: kept, cut_member_id: Some(member.id.clone()) };
        }
        spent += length;
        kept.push(ComposedMemberBody { id: member.id.clone(), content: content.clone() });
    }
    ComposedUnitBody { unit: unit.clone(), bodies: kept, cut_member_id: None }
}
