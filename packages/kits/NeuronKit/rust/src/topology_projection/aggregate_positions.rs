// topology_projection/aggregate_positions.rs
//
// The `aggregate_positions` function.

use std::collections::{BTreeMap, HashMap};

use super::Point;
use super::bridge_key::BridgeKey;
use super::bridge_value::BridgeValue;
use super::hash_direction::hash_direction;

pub(super) fn aggregate_positions(
    keys: Vec<String>,
    previous: &HashMap<String, Point>,
    bridges: &BTreeMap<BridgeKey, BridgeValue>,
    radius: f64,
    fallback_center: Point,
) -> HashMap<String, Point> {
    let mut keys = keys;
    keys.sort();
    let mut positions = HashMap::new();
    for key in &keys {
        if let Some(old) = previous.get(key) {
            positions.insert(key.clone(), *old);
        }
    }
    for key in &keys {
        if positions.contains_key(key) {
            continue;
        }
        let neighbors: Vec<(Point, f64)> = bridges
            .iter()
            .filter_map(|(bridge, value)| {
                let other = if bridge.source == *key {
                    &bridge.target
                } else if bridge.target == *key {
                    &bridge.source
                } else {
                    return None;
                };
                positions
                    .get(other)
                    .copied()
                    .map(|point| (point, value.weight.max(0.01)))
            })
            .collect();
        let point = if neighbors.is_empty() {
            fallback_center
                .add(hash_direction(key).scale(radius))
                .bounded()
        } else {
            let total: f64 = neighbors.iter().map(|(_, weight)| weight).sum();
            neighbors
                .into_iter()
                .fold(Point::zero(), |sum, (point, weight)| {
                    sum.add(point.scale(weight / total))
                })
                .add(hash_direction(key).scale(radius * 0.28))
                .bounded()
        };
        positions.insert(key.clone(), point);
    }
    if previous.is_empty() {
        let anchors = positions.clone();
        for _ in 0..12 {
            let mut next = positions.clone();
            for key in &keys {
                let neighbors: Vec<(Point, f64)> = bridges
                    .iter()
                    .filter_map(|(bridge, value)| {
                        let other = if bridge.source == *key {
                            &bridge.target
                        } else if bridge.target == *key {
                            &bridge.source
                        } else {
                            return None;
                        };
                        positions
                            .get(other)
                            .copied()
                            .map(|point| (point, value.weight.max(0.01)))
                    })
                    .collect();
                if neighbors.is_empty() {
                    continue;
                }
                let total: f64 = neighbors.iter().map(|(_, weight)| weight).sum();
                let average = neighbors
                    .into_iter()
                    .fold(Point::zero(), |sum, (point, weight)| {
                        sum.add(point.scale(weight / total))
                    });
                next.insert(
                    key.clone(),
                    anchors[key].scale(0.76).add(average.scale(0.24)).bounded(),
                );
            }
            positions = next;
        }
    }
    positions
}
