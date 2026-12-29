//! `tunnel_kind_wire`: a tunnel kind's camelCase wire spelling, shared by the
//! estate memory service and the knowledge journal.

use locus_kit::tunnel_operational::TunnelKind;

/// The camelCase wire spelling of `kind` (`derivesFrom`, `respondsTo`).
///
/// An explicit match, because `format!("{:?}")` gives the PascalCase variant
/// name (`DerivesFrom`) and lowercasing that loses the humps (`derivesfrom`).
pub(super) fn tunnel_kind_wire(kind: TunnelKind) -> String {
    match kind {
        TunnelKind::Supersedes  => "supersedes".to_owned(),
        TunnelKind::References  => "references".to_owned(),
        TunnelKind::Blocks      => "blocks".to_owned(),
        TunnelKind::Validates   => "validates".to_owned(),
        TunnelKind::Contradicts => "contradicts".to_owned(),
        TunnelKind::DerivesFrom => "derivesFrom".to_owned(),
        TunnelKind::Covers      => "covers".to_owned(),
        TunnelKind::Elaborates  => "elaborates".to_owned(),
        TunnelKind::RespondsTo  => "respondsTo".to_owned(),
        TunnelKind::Parent      => "parent".to_owned(),
    }
}
