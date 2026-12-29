// codechi:test zit
use super::support::*;

// -----------------------------------------------------------------
// tunnels_from_wing — estate-level read over the association graph.
// -----------------------------------------------------------------

fn tunnel_frame(source: &str, target: &str, label: &str) -> TunnelCaptureFrame {
    TunnelCaptureFrame::new(source, "r1", target, "r2", label, "bilby")
}

#[test]
fn tunnels_from_wing_returns_outgoing() {
    let estate = make_estate();
    estate
        .capture_tunnel(tunnel_frame("study", "kitchen", "links"), 1_700_000_001)
        .unwrap();
    estate
        .capture_tunnel(tunnel_frame("study", "garden", "relates"), 1_700_000_002)
        .unwrap();

    let tunnels = estate.tunnels_from_wing("study").unwrap();
    assert_eq!(tunnels.len(), 2);
    let targets: std::collections::BTreeSet<&str> =
        tunnels.iter().map(|t| t.target_wing.as_str()).collect();
    assert_eq!(targets, ["garden", "kitchen"].into_iter().collect());
    assert!(tunnels.iter().all(|t| t.source_wing == "study"));
}

#[test]
fn tunnels_from_wing_excludes_restricted_and_secret_edges() {
    // The tunnel graph read must apply the same no-claims sensitivity
    // ceiling as drawer recall: Normal tier (normal + elevated) visible,
    // restricted/secret excluded — so a lens reading the graph never sees
    // a sensitive edge the store query (wing + tombstone only) would leak.
    use crate::adjectives::AdjectiveSensitivity;
    let estate = make_estate();
    // A normal edge (adjective_bitmap 0) — visible.
    estate
        .capture_tunnel(tunnel_frame("study", "kitchen", "normal-link"), 1_700_000_001)
        .unwrap();
    // Restricted and secret edges filed directly with sensitivity bits set
    // (bits 6–11 hold the sensitivity raw value).
    for (target, sens) in [
        ("vault", AdjectiveSensitivity::Restricted),
        ("safe", AdjectiveSensitivity::Secret),
    ] {
        let mut t = crate::tunnel::Tunnel::new(
            format!("t-{target}"),
            "study".into(), "r1".into(),
            target.into(), "r2".into(),
            "sensitive-link".into(), "bilby".into(), 1_700_000_003,
        );
        t.adjective_bitmap = sens.raw_value() << 6;
        estate.add_tunnel(&t).unwrap();
    }

    let tunnels = estate.tunnels_from_wing("study").unwrap();
    let targets: std::collections::BTreeSet<&str> =
        tunnels.iter().map(|t| t.target_wing.as_str()).collect();
    assert_eq!(
        targets,
        ["kitchen"].into_iter().collect(),
        "only the Normal-tier edge is visible; restricted/secret excluded"
    );
}

#[test]
fn tunnels_from_wing_is_empty_for_unlinked_wing() {
    let estate = make_estate();
    estate
        .capture_tunnel(tunnel_frame("study", "kitchen", "links"), 1_700_000_001)
        .unwrap();

    let tunnels = estate.tunnels_from_wing("attic").unwrap();
    assert!(tunnels.is_empty());
}

#[test]
fn tunnels_from_wing_is_scoped_to_source_wing() {
    let estate = make_estate();
    estate
        .capture_tunnel(tunnel_frame("study", "kitchen", "a"), 1_700_000_001)
        .unwrap();
    estate
        .capture_tunnel(tunnel_frame("garden", "kitchen", "b"), 1_700_000_002)
        .unwrap();

    let from_study = estate.tunnels_from_wing("study").unwrap();
    assert_eq!(from_study.len(), 1);
    assert_eq!(from_study[0].source_wing, "study");
}
