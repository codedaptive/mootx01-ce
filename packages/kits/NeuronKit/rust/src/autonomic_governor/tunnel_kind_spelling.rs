// autonomic_governor/tunnel_kind_spelling.rs
//
// The `tunnel_kind_spelling` function.

use locus_kit::tunnel_operational::TunnelKind;

/// The snapshot wire spelling of a tunnel kind: the Swift case name.
pub(super) fn tunnel_kind_spelling(kind: TunnelKind) -> &'static str {
    match kind {
        TunnelKind::Supersedes => "supersedes",
        TunnelKind::References => "references",
        TunnelKind::Blocks => "blocks",
        TunnelKind::Validates => "validates",
        TunnelKind::Contradicts => "contradicts",
        TunnelKind::DerivesFrom => "derivesFrom",
        TunnelKind::Covers => "covers",
        TunnelKind::Elaborates => "elaborates",
        TunnelKind::RespondsTo => "respondsTo",
        TunnelKind::Parent => "parent",
    }
}
