// EstateCoordinator::sources_placement: where an import's admitted sources sit.

use std::collections::BTreeMap;

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};

use super::SourcesPlacement;

impl EstateCoordinator {
    /// Where an import's sources sit: the wings and rooms holding at least
    /// one admitted source among `ids`, from the sources' own drawer rows
    /// and node chains. It reads one batched drawer query and one node read
    /// per distinct parent, and no wing cohort, so the import tail's cost
    /// follows what it wrote and not the size of the estate.
    pub(crate) fn sources_placement(&self, handle: &EstateHandle, ids: &[String])
        -> Result<SourcesPlacement, SignalReadError> {
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let mut placement = SourcesPlacement::default();
        if ids.is_empty() { return Ok(placement); }
        let nodes = estate.node_store().ok_or_else(|| SignalReadError::Underlying("no node store".into()))?;
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let drawers = estate.get_drawers(&id_refs).map_err(signal_underlying)?;
        // parent node id -> (wing, room) of its chain; most sources of one
        // import share a few parents.
        let mut chains: BTreeMap<String, Option<(String, Option<(String, String)>)>> = BTreeMap::new();
        for drawer in drawers.iter().filter(|d| Self::wing_lexicon_admits(d)) {
            if !chains.contains_key(&drawer.parent_node_id) {
                let mut room = None;
                let mut wing = None;
                let mut next = uuid::Uuid::parse_str(&drawer.parent_node_id).ok();
                while let Some(node_id) = next {
                    let Some(node) = nodes.get_node(node_id)
                        .map_err(signal_underlying)? else { break; };
                    if node.tombstoned_hlc.is_some() { break; }
                    if node.depth == 1 { wing = Some(node.id.to_string().to_lowercase()); break; }
                    if node.depth == 2 { room = Some((node.id.to_string(), node.display_name.clone())); }
                    next = node.parent_id;
                }
                chains.insert(drawer.parent_node_id.clone(), wing.map(|w| (w, room)));
            }
            let Some(Some((wing, room))) = chains.get(&drawer.parent_node_id) else { continue; };
            placement.sources.insert(drawer.id.clone());
            placement.wings.insert(wing.clone());
            if let Some((room_id, name)) = room {
                placement.rooms.insert(room_id.clone(), (name.clone(), wing.clone()));
            }
        }
        Ok(placement)
    }
}
