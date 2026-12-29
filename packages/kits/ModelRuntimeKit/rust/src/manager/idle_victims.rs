use super::{Inner, idle_eligible};

/// The idle backends to unload so `shortfall` bytes come free, least recently
/// used first (ties by package ID, so the choice is deterministic), never
/// `package_id` itself; empty when every idle backend together frees less.
pub(super) fn idle_victims(state:&Inner,shortfall:i64,package_id:&str)->Vec<String> {
    let mut idle:Vec<_>=state.loaded.iter().filter(|(id,_)|id.as_str()!=package_id && idle_eligible(state,id))
        .map(|(id,loaded)|(loaded.last_use,id.clone())).collect();
    idle.sort();
    let mut freed=0i64;
    let mut victims=Vec::new();
    for (_,id) in idle {
        freed=freed.saturating_add(state.registered.get(&id).map(|r|r.descriptor.estimated_peak_bytes).unwrap_or(0));
        victims.push(id);
        if freed>=shortfall { return victims; }
    }
    Vec::new()
}
