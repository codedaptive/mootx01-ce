// codechi:test zit
//! Fail-closed decode through the Drawer, KGFact, Tunnel and Proposal accessors.

use locus_kit::adjectives::{AdjectiveSensitivity, State, Trust};
use locus_kit::drawer::Drawer;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::kg_fact::KGFact;
use locus_kit::proposal::Proposal;
use locus_kit::tunnel::Tunnel;
use uuid::Uuid;

use super::support::NOW;

// --- The same named raws, through each entity accessor. Each raw is written
// into its own 6-bit field of the adjective bitmap. Negatives and 64 cannot be
// written into a 6-bit field, so they are covered by the enum tests in `enum_decode.rs`. ---

fn drawer_with_bitmap(bitmap: i64) -> Drawer {
    let mut d = Drawer::new(&Uuid::new_v4().to_string(), "accessor", &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
    d.adjective_bitmap = bitmap;
    d
}

#[test]
fn drawer_accessors_decode_named_reserved_raws_fail_closed() {
    for raw in [4i64, 63] {
        assert_eq!(drawer_with_bitmap(raw).state(), State::Rejected, "drawer state raw {raw}");
    }
    for raw in [7i64, 63] {
        assert_eq!(drawer_with_bitmap(raw << 18).trust(), Trust::Ambient, "drawer trust raw {raw}");
    }
    for raw in [1i64, 40, 63] {
        assert_eq!(
            drawer_with_bitmap(raw << 6).adjective_sensitivity(),
            AdjectiveSensitivity::Secret,
            "drawer sensitivity raw {raw}"
        );
    }
}

fn fact_with_bitmap(bitmap: i64) -> KGFact {
    let mut f = KGFact::new("f-1".to_string(), "s".to_string(), "p".to_string(), "o".to_string(), "d-1".to_string(), NOW);
    f.adjective_bitmap = bitmap;
    f
}

#[test]
fn kg_fact_accessors_decode_named_reserved_raws_fail_closed() {
    for raw in [4i64, 63] {
        assert_eq!(fact_with_bitmap(raw).state(), State::Rejected, "fact state raw {raw}");
    }
    for raw in [7i64, 63] {
        assert_eq!(fact_with_bitmap(raw << 18).trust(), Trust::Ambient, "fact trust raw {raw}");
    }
    for raw in [1i64, 40, 63] {
        assert_eq!(
            fact_with_bitmap(raw << 6).adjective_sensitivity(),
            AdjectiveSensitivity::Secret,
            "fact sensitivity raw {raw}"
        );
    }
}

fn tunnel_with_bitmap(bitmap: i64) -> Tunnel {
    let mut t = Tunnel::new(
        "t-1".to_string(),
        "w".to_string(),
        "r".to_string(),
        "w".to_string(),
        "r2".to_string(),
        "references".to_string(),
        "test-agent".to_string(),
        NOW,
    );
    t.adjective_bitmap = bitmap;
    t
}

#[test]
fn tunnel_sensitivity_decodes_named_reserved_raws_fail_closed() {
    for raw in [1i64, 40, 63] {
        assert_eq!(
            tunnel_with_bitmap(raw << 6).adjective_sensitivity(),
            AdjectiveSensitivity::Secret,
            "tunnel sensitivity raw {raw}"
        );
    }
}

fn proposal_with_bitmap(bitmap: i64) -> Proposal {
    let mut p = Proposal::new("p-1".to_string(), "d-1".to_string(), LatticeAnchor::udc("547"), NOW);
    p.adjective_bitmap = bitmap;
    p
}

#[test]
fn proposal_accessors_decode_named_reserved_raws_fail_closed() {
    for raw in [4i64, 63] {
        assert_eq!(proposal_with_bitmap(raw).state(), State::Rejected, "proposal state raw {raw}");
    }
    for raw in [1i64, 40, 63] {
        assert_eq!(
            proposal_with_bitmap(raw << 6).adjective_sensitivity(),
            AdjectiveSensitivity::Secret,
            "proposal sensitivity raw {raw}"
        );
    }
}
