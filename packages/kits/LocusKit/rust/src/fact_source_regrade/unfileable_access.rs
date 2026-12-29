use super::*;

/// Why no row may hold an adjective bitmap: an undeclared value
/// ([`undeclared_access`]), or secret sensitivity with public exportability
/// (I-22). `None` when it is fileable. The seam's refusal for drawers, kg_facts
/// and tunnels, and the refusal of `add_kg_fact`, `add_tunnel` and
/// `stamp_tunnel_adjective_bitmap` (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
/// Receiver, Refusals, Tunnels, and The local tunnel writers).
pub fn unfileable_access(bits: i64) -> Option<&'static str> {
    if let Some(detail) = undeclared_access(bits) { return Some(detail); }
    if without_i22(bits) != bits {
        return Some("adjectiveBitmap: secret sensitivity (bits 6-11) with public exportability (bits 12-17), I-22");
    }
    None
}
