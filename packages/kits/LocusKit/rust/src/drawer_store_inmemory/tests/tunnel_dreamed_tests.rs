// codechi:test zit
//! `Tunnel::is_dreamed` on a declared and a dreamed tunnel.
use super::*;

#[test]
fn declared_tunnel_has_is_dreamed_false() {
    let t = declared_tunnel("td-declared");
    assert!(!t.is_dreamed(), "declared tunnel must have is_dreamed = false");
}

#[test]
fn dreamed_tunnel_has_is_dreamed_true() {
    let t = dreamed_tunnel("td-dreamed");
    assert!(t.is_dreamed(), "dreamed tunnel must have is_dreamed = true");
}
