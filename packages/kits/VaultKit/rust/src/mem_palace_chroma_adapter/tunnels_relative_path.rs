/// `tunnels.json` location under the palace root. Optional — a palace
/// with no explicit tunnels has no file (MemPalace `_load_tunnels`
/// treats absence as the empty list; so does this adapter).
pub(crate) const TUNNELS_RELATIVE_PATH: &str = "tunnels.json";
