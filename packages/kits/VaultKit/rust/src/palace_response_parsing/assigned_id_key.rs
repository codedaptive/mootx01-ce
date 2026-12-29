/// The response key that carries the assigned row id for one noun's write tool.
pub fn assigned_id_key(noun: crate::palace_item::PalaceNoun) -> &'static str {
    use crate::palace_item::PalaceNoun;
    match noun {
        PalaceNoun::Drawer => "drawer_id",
        // create_tunnel returns the symmetric tunnel id under the bare `id`
        // key (not `tunnel_id`) — empirically determined against the live
        // server (v3.3.3).
        PalaceNoun::Tunnel => "id",
        PalaceNoun::KgFact => "triple_id",
        PalaceNoun::DiaryEntry => "entry_id",
    }
}
