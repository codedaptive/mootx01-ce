// autonomic_governor/tunnel_lifecycle_spelling.rs
//
// The `tunnel_lifecycle_spelling` function.

use locus_kit::tunnel_operational::TunnelLifecycle;

/// The snapshot wire spelling of a tunnel lifecycle.
pub(super) fn tunnel_lifecycle_spelling(lifecycle: TunnelLifecycle) -> &'static str {
    match lifecycle {
        TunnelLifecycle::Active => "active",
        TunnelLifecycle::Proposed => "proposed",
        TunnelLifecycle::Superseded => "superseded",
        TunnelLifecycle::Withdrawn => "withdrawn",
    }
}
