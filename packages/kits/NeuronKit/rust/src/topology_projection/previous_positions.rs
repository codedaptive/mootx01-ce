// topology_projection/previous_positions.rs
//
// The `previous_positions` function.

use std::collections::HashMap;

use super::Point;
use super::previous_aggregate::PreviousAggregate;

pub(super) fn previous_positions(aggregates: &[PreviousAggregate]) -> HashMap<String, Point> {
    aggregates
        .iter()
        .filter_map(|aggregate| {
            Some((
                aggregate.stable_key.clone(),
                Point {
                    x: aggregate.x?,
                    y: aggregate.y?,
                    z: aggregate.z?,
                },
            ))
        })
        .collect()
}
