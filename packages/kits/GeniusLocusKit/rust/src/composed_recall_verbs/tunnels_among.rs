// EstateCoordinator::tunnels_among: active tunnels whose two ends are both in a set.

use std::collections::HashSet;

use locus_kit::tunnel::{Tunnel, TunnelReadDirection};
use locus_kit::tunnel_operational::TunnelKind;

use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Active tunnels of `kinds` whose two ends are both in `ids`, in the
    /// read's `filed_at` then id order: one batched outgoing read over `ids`
    /// (every tunnel with both ends in the set has its source in it).
    pub fn tunnels_among(
        &self,
        handle: &EstateHandle,
        ids: &[String],
        kinds: &[TunnelKind],
    ) -> Result<Vec<Tunnel>, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        if ids.is_empty() || kinds.is_empty() {
            return Ok(Vec::new());
        }
        let members: HashSet<String> = ids.iter().map(|id| id.to_lowercase()).collect();
        Ok(self
            .active_tunnels_touching(handle, kinds, ids, TunnelReadDirection::Outgoing)?
            .into_iter()
            .filter(|t| match (&t.source_drawer_id, &t.target_drawer_id) {
                (Some(s), Some(g)) => members.contains(&s.to_lowercase()) && members.contains(&g.to_lowercase()),
                _ => false,
            })
            .collect())
    }
}
