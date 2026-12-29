// codechi:test zit
use crate::tunnel_operational::TunnelKind;

#[test]
fn tunnel_kind_raw_values_match_swift() {
    assert_eq!(TunnelKind::Supersedes.raw_value(), 0);
    assert_eq!(TunnelKind::References.raw_value(), 1);
    assert_eq!(TunnelKind::Blocks.raw_value(), 2);
    assert_eq!(TunnelKind::Validates.raw_value(), 3);
    assert_eq!(TunnelKind::Contradicts.raw_value(), 4);
    assert_eq!(TunnelKind::DerivesFrom.raw_value(), 5);
    assert_eq!(TunnelKind::Covers.raw_value(), 6);
    assert_eq!(TunnelKind::Elaborates.raw_value(), 7);
    assert_eq!(TunnelKind::RespondsTo.raw_value(), 8);
    assert_eq!(TunnelKind::Parent.raw_value(), 9);
}

#[test]
fn tunnel_kind_from_raw_falls_back_to_references() {
    assert_eq!(TunnelKind::from_raw(0), TunnelKind::Supersedes);
    assert_eq!(TunnelKind::from_raw(8), TunnelKind::RespondsTo);
    assert_eq!(TunnelKind::from_raw(9), TunnelKind::Parent);
    assert_eq!(TunnelKind::from_raw(10), TunnelKind::References);
    assert_eq!(TunnelKind::from_raw(-1), TunnelKind::References);
}
