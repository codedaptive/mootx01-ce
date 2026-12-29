// topology_projection/previous_point.rs
//
// The `previous_point` function.

use super::Point;
use super::previous_node::PreviousNode;

pub(super) fn previous_point(node: &PreviousNode) -> Option<Point> {
    Some(Point {
        x: node.x?,
        y: node.y?,
        z: node.z?,
    })
}
