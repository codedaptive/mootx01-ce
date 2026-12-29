// codechi:test zit
//! The lifecycle decode vector: raws 4-7 decode to `Withdrawn`.

use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};
use super::support::tunnel;

/// A lifecycle raw in bits 3-5 and the case it must decode to. Raws 0-3 are
/// declared; raws 4-7 are undeclared and must decode to `Withdrawn`.
const VECTORS: [(i64, TunnelLifecycle); 8] = [
    (0, TunnelLifecycle::Active),
    (1, TunnelLifecycle::Proposed),
    (2, TunnelLifecycle::Superseded),
    (3, TunnelLifecycle::Withdrawn),
    (4, TunnelLifecycle::Withdrawn),
    (5, TunnelLifecycle::Withdrawn),
    (6, TunnelLifecycle::Withdrawn),
    (7, TunnelLifecycle::Withdrawn),
];

/// LOCUSKIT_SPEC § B-8c decode vector: raws 0-3 decode to their declared case, and raws 4-7 decode
/// to `Withdrawn`. Decoding leaves the stored bitmap as it was.
#[test]
fn lifecycle_decodes_undeclared_raws_four_through_seven_as_withdrawn() {
    let mut mismatches = Vec::new();
    for (raw, expected) in VECTORS {
        let edge = tunnel("decode", raw, TunnelKind::References, None, None);
        if edge.lifecycle() != expected {
            mismatches.push(format!("raw {raw}: expected {expected:?}, decoded {:?}", edge.lifecycle()));
        }
        if edge.operational_bitmap != raw << 3 {
            mismatches.push(format!("raw {raw}: decoding changed the bitmap to {}", edge.operational_bitmap));
        }
    }
    assert!(mismatches.is_empty(), "lifecycle decode mismatches:\n{}", mismatches.join("\n"));
}
