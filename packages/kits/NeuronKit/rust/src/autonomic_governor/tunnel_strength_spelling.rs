// autonomic_governor/tunnel_strength_spelling.rs
//
// The `tunnel_strength_spelling` function.

use locus_kit::tunnel_operational::TunnelStrength;

/// The snapshot wire spelling of a tunnel strength.
pub(super) fn tunnel_strength_spelling(strength: TunnelStrength) -> &'static str {
    match strength {
        TunnelStrength::Weak => "weak",
        TunnelStrength::Normal => "normal",
        TunnelStrength::Strong => "strong",
        TunnelStrength::LoadBearing => "loadBearing",
    }
}
