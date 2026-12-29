use std::collections::HashSet;

use locus_kit::default_wings::{charter_drawer_id, DEFAULT_WINGS, HINT_ROOM};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;

use super::ReclaimRefusal;

pub(crate) fn seeded_only_verdict(store: &dyn DrawerStore) -> Result<Option<ReclaimRefusal>, LocusKitError> {
    let charter_ids: HashSet<String> = (0..DEFAULT_WINGS.len()).map(charter_drawer_id).collect();
    let user_content = |what: String| Ok(Some(ReclaimRefusal::UserContent(what)));

    let seeded_room = |wing: &str, name: &str| name == HINT_ROOM && DEFAULT_WINGS.iter().any(|w| w.name == wing);
    if let Some(room) = store.list_rooms(None)?.iter().find(|room| !seeded_room(&room.wing, &room.name)) {
        return user_content(format!("a room '{}/{}' outside the seeded charter rooms", room.wing, room.name));
    }
    if let Some(drawer) = store.all_drawers()?.iter().find(|drawer| !charter_ids.contains(&drawer.id)) {
        return user_content(format!("a drawer ({}) that is not a charter hint", drawer.id));
    }
    if let Some(fact) = store.all_kg_facts()?.iter().find(|fact| !charter_ids.contains(&fact.source_drawer_id)) {
        return user_content(format!("a fact ({}) not derived from a charter hint", fact.id));
    }
    let from_charter = |source: &Option<String>| source.as_ref().is_some_and(|id| charter_ids.contains(id));
    if let Some(tunnel) = store.all_tunnels()?.iter().find(|tunnel| !from_charter(&tunnel.source_drawer_id)) {
        return user_content(format!("a tunnel ({}) not derived from a charter hint", tunnel.id));
    }
    if let Some(entry) = store.all_diary_entries()?.first() {
        return user_content(format!("a diary entry ({})", entry.id));
    }
    Ok(None)
}
