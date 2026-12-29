// topology_projection/select_representative.rs
//
// The `select_representative` function.

pub(super) fn select_representative(slot: &mut Option<(String, f64)>, id: &str, score: f64) {
    if slot.as_ref().map_or(true, |old| {
        score > old.1 || (score == old.1 && id < old.0.as_str())
    }) {
        *slot = Some((id.into(), score));
    }
}
