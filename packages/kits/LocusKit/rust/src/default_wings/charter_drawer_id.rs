/// Fixed drawer id for the default-wing charter at `index` in `DEFAULT_WINGS`
/// (index 0 → …0001). Seed data carries well-known IDs so charters are
/// directly addressable and never enter random-UUID tie-break noise.
/// Must stay identical to the other port's declaration.
pub fn charter_drawer_id(index: usize) -> String {
    format!("00000000-0000-0000-0000-{:012X}", index + 1)
}
