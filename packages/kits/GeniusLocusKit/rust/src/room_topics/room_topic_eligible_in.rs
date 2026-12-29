use super::RoomTopicCandidate;
use crate::signal_read::{signal_underlying, SignalReadError};
use locus_kit::estate::Estate;
use uuid::Uuid;

pub(crate) fn room_topic_eligible_in(estate: &Estate, room_id: &str, max_documents: usize)
    -> Result<Vec<RoomTopicCandidate>, SignalReadError> {
    let room_uuid = Uuid::parse_str(room_id).map_err(|e| SignalReadError::Underlying(e.to_string()))?;
    let nodes = estate.node_store().ok_or_else(|| SignalReadError::Underlying("no node store".into()))?;
    let room = nodes.get_node(room_uuid).map_err(signal_underlying)?
        .filter(|n| n.depth == 2 && n.tombstoned_hlc.is_none())
        .ok_or_else(|| SignalReadError::Underlying("invalid room ID".into()))?;
    let wing_id = room.parent_id.ok_or_else(|| SignalReadError::Underlying("room without a wing".into()))?;
    let wing = nodes.get_node(wing_id).map_err(signal_underlying)?
        .ok_or_else(|| SignalReadError::Underlying("room without a wing".into()))?;
    let mut drawers = estate.drawers_in_wing_room(&wing.display_name, &room.display_name)
        .map_err(signal_underlying)?;
    drawers.sort_by(|a, b| a.id.cmp(&b.id));
    let room_key = room.id.to_string().to_lowercase();
    let mut eligible = Vec::new();
    for drawer in &drawers {
        let state = drawer.adjective_bitmap & 0x3f;
        let tier = (drawer.adjective_bitmap >> 6) & 0x3f;
        if state > 3 || (tier != 0 && tier != 16) || drawer.tombstoned_at.is_some() { continue; }
        let Ok(chest_uuid) = Uuid::parse_str(&drawer.parent_node_id) else { continue; };
        let chest_key = chest_uuid.to_string().to_lowercase();
        if chest_key == room_key { continue; }
        eligible.push(RoomTopicCandidate { id: drawer.id.clone(), chest_id: chest_key, state, tier });
        if eligible.len() > max_documents { break; }
    }
    Ok(eligible)
}
