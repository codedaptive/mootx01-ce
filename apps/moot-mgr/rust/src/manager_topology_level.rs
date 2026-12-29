//! `MootManager::topology_level_payload`: one `/api/graph` v4 level from the stats store's
//! latest topology snapshot. Twin of Swift `MootManager+TopologyLevel.swift`.

use super::{ManagerError, MootManager};
use crate::topology_level::topology_level;
use crate::topology_level_payload::TopologyLevelPayload;

/// The bounds the served levels use: the wing level's room bridges, and the room level's
/// drawers and edges.
const BRIDGE_LIMIT: usize = 2_000;
const DRAWER_LIMIT: usize = 2_000;
const EDGE_LIMIT: usize = 12_000;

impl MootManager {
    /// The `level` ("wings", "wing" or "room") of `estate`'s latest snapshot, focused on
    /// `focus`. The governor keys snapshot rows by the uppercase hyphenated UUID, so the
    /// lookup uses the ASCII-uppercase of `estate`; an absent, empty or "all" estate reads the
    /// newest snapshot across estates. No snapshot gives the pending payload. A store that is
    /// not open or a failed read is an error.
    pub fn topology_level_payload(
        &self,
        level: &'static str,
        focus: Option<&str>,
        estate: Option<&str>,
    ) -> Result<TopologyLevelPayload, ManagerError> {
        let key = estate
            .filter(|estate| !estate.is_empty() && *estate != "all")
            .map(str::to_ascii_uppercase);
        let data = self.require_store()?.latest_topology_snapshot(key.as_deref())?;
        let data = data.as_deref().map(str::as_bytes);
        Ok(topology_level(data, level, focus, estate, BRIDGE_LIMIT, DRAWER_LIMIT, EDGE_LIMIT))
    }
}
