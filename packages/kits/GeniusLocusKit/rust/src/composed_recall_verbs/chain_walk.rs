// EstateCoordinator::chain_walk: ids reached from anchors along active tunnels, breadth first.

use std::collections::{HashMap, HashSet};

use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Ids reached from `anchors` along active tunnels of `kinds`, breadth
    /// first, to `depth` steps: one batched tunnel read per step over the
    /// step's frontier. `Outgoing` follows a tunnel from its source to its
    /// target, `Incoming` from its target to its source, `Both` either way.
    /// Each step's new ids are sorted ascending (UTF-8 byte order) and
    /// appended; an id already reached, and every anchor, is never returned. A
    /// room-level end (no drawer) is not followed. Ids compare
    /// case-insensitively and keep the spelling the tunnel stores (the first
    /// spelling read, in the read's `filed_at` then id order).
    ///
    /// `ceiling` is a DENIAL-OF-SERVICE GUARD, not a ranking knob
    /// (`CHAIN_WALK_CEILING` is the recall pool's ceiling): the walk stops
    /// when the result holds `ceiling` ids, keeping the first `ceiling` in
    /// step order. `depth == 0`, `ceiling == 0` or no kinds read nothing.
    pub fn chain_walk(
        &self,
        handle: &EstateHandle,
        anchors: &[String],
        kinds: &[TunnelKind],
        direction: TunnelReadDirection,
        depth: usize,
        ceiling: usize,
    ) -> Result<Vec<String>, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        if depth == 0 || ceiling == 0 || kinds.is_empty() {
            return Ok(Vec::new());
        }
        let mut visited: HashSet<String> = HashSet::new();
        let mut frontier: Vec<String> = Vec::new();
        for anchor in anchors {
            if visited.insert(anchor.to_lowercase()) {
                frontier.push(anchor.clone());
            }
        }
        let mut result: Vec<String> = Vec::new();
        for _ in 0..depth {
            if frontier.is_empty() {
                break;
            }
            let in_frontier: HashSet<String> = frontier.iter().map(|id| id.to_lowercase()).collect();
            let tunnels = self.active_tunnels_touching(handle, kinds, &frontier, direction)?;
            let mut found: HashMap<String, String> = HashMap::new();
            let reach = |far: &Option<String>, found: &mut HashMap<String, String>| {
                if let Some(far) = far {
                    let key = far.to_lowercase();
                    if !visited.contains(&key) {
                        found.entry(key).or_insert_with(|| far.clone());
                    }
                }
            };
            for tunnel in &tunnels {
                if direction != TunnelReadDirection::Incoming {
                    if let Some(source) = &tunnel.source_drawer_id {
                        if in_frontier.contains(&source.to_lowercase()) {
                            reach(&tunnel.target_drawer_id, &mut found);
                        }
                    }
                }
                if direction != TunnelReadDirection::Outgoing {
                    if let Some(target) = &tunnel.target_drawer_id {
                        if in_frontier.contains(&target.to_lowercase()) {
                            reach(&tunnel.source_drawer_id, &mut found);
                        }
                    }
                }
            }
            let mut step: Vec<String> = found.into_values().collect();
            step.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
            for id in &step {
                visited.insert(id.to_lowercase());
            }
            let room = ceiling - result.len();
            if step.len() >= room {
                result.extend(step.into_iter().take(room));
                break;
            }
            result.extend(step.iter().cloned());
            frontier = step;
        }
        Ok(result)
    }
}
