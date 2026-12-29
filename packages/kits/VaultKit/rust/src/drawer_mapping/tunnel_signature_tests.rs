// codechi:test rit
use super::DrawerMapping;
use locus_kit::tunnel_operational::TunnelKind;

#[test]
fn tunnel_signature_is_the_five_part_key() {
    assert_eq!(DrawerMapping::tunnel_signature("w", "r", "T/R", "x\u{1F}y", TunnelKind::References), "1:w1:r3:T/R3:x\u{1F}y1:1");
}

#[test]
fn tunnel_collision_pair_differs() {
    assert_ne!(
        DrawerMapping::tunnel_signature("w", "r", "T/R", "x\u{1F}y", TunnelKind::References),
        DrawerMapping::tunnel_signature("w", "r", "T/R\u{1F}x", "y", TunnelKind::References),
    );
}

#[test]
fn tunnel_each_part_matters() {
    let signature = DrawerMapping::tunnel_signature("w", "r", "T/R", "label", TunnelKind::References);
    assert_eq!(signature, DrawerMapping::tunnel_signature("w", "r", "T/R", "label", TunnelKind::References));
    for (wing, room, target, label, kind) in [
        ("v", "r", "T/R", "label", TunnelKind::References),
        ("w", "s", "T/R", "label", TunnelKind::References),
        ("w", "r", "T/S", "label", TunnelKind::References),
        ("w", "r", "T/R", "other", TunnelKind::References),
        ("w", "r", "T/R", "label", TunnelKind::Blocks),
    ] {
        assert_ne!(signature, DrawerMapping::tunnel_signature(wing, room, target, label, kind));
    }
}
