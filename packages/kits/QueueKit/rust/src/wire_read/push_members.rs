// push_members: one container's arena nodes matched to its entries, for the `-0` rewrite.

use std::collections::HashMap;

use serde_json::Value;

use super::Member;

/// Push each arena node in `nodes` (members of the container `value`) onto
/// `stack` with the value it names, in one pass over the container's
/// entries. A node whose member the container lacks is skipped. Returns how
/// many nodes were matched.
pub(super) fn push_members<'v>(
    value: &'v mut Value,
    nodes: &[usize],
    arena: &[(Option<usize>, Member)],
    stack: &mut Vec<(&'v mut Value, usize)>,
) -> usize {
    if nodes.is_empty() {
        return 0;
    }
    let before = stack.len();
    match value {
        Value::Object(map) => {
            let wanted: HashMap<&str, usize> = nodes.iter()
                .filter_map(|&n| match &arena[n].1 { Member::Key(k) => Some((k.as_str(), n)), _ => None })
                .collect();
            for (k, v) in map.iter_mut() {
                if let Some(&n) = wanted.get(k.as_str()) {
                    stack.push((v, n));
                }
            }
        }
        Value::Array(items) => {
            let wanted: HashMap<usize, usize> = nodes.iter()
                .filter_map(|&n| match &arena[n].1 { Member::Index(i) => Some((*i, n)), _ => None })
                .collect();
            for (i, v) in items.iter_mut().enumerate() {
                if let Some(&n) = wanted.get(&i) {
                    stack.push((v, n));
                }
            }
        }
        _ => {}
    }
    stack.len() - before
}
