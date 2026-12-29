// order_units: orders units by their first or last time.

use super::first_id::first_id;
use super::{ComposedUnit, UnitOrder};

/// Order units by their first or last time, oldest first or newest first;
/// ties by first member id ascending (an empty unit's id is the empty
/// string), then by position.
pub fn order_units(units: &[ComposedUnit], by: UnitOrder, newest_first: bool) -> Vec<ComposedUnit> {
    let time = |u: &ComposedUnit| match by {
        UnitOrder::FirstTime => u.first_time,
        UnitOrder::LastTime => u.last_time,
    };
    let mut indexed: Vec<(usize, &ComposedUnit)> = units.iter().enumerate().collect();
    indexed.sort_by(|(ia, a), (ib, b)| {
        let by_time = if newest_first { time(b).cmp(&time(a)) } else { time(a).cmp(&time(b)) };
        by_time.then_with(|| first_id(a).as_bytes().cmp(first_id(b).as_bytes())).then_with(|| ia.cmp(ib))
    });
    indexed.into_iter().map(|(_, u)| u.clone()).collect()
}
