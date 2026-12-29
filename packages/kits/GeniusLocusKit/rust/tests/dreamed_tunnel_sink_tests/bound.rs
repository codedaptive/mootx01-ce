// codechi:test rit
//! Twin of Swift `DreamedTunnelBoundTests`.

use genius_locus_kit::DreamedTunnelOutcome;
use uuid::Uuid;

use super::support::{NOW, drawer, gated, open, pair};

// Gate 5: the bound counts creates and revivals together. With a limit of
// two, a revival and a create are written and the third write is refused.
#[test]
fn bound_counts_creates_and_revivals() {
    let (coordinator, handle) = open();
    let a = drawer(&coordinator, &handle, "alpha");
    let b = drawer(&coordinator, &handle, "beta");
    let c = drawer(&coordinator, &handle, "gamma");
    let d = drawer(&coordinator, &handle, "delta");
    let retired = Uuid::new_v4();
    coordinator
        .write_dreamed_tunnels(&handle, &[gated(&a, &b, retired)], 10, "dreaming-daemon", NOW)
        .expect("create");
    coordinator
        .retire_tunnel(&handle, &pair(&coordinator, &handle, &a, &b)[0].id, "dreaming-daemon", NOW / 1_000)
        .expect("retire");
    let created = Uuid::new_v4();

    let report = coordinator
        .write_dreamed_tunnels(
            &handle,
            &[gated(&a, &b, Uuid::new_v4()), gated(&a, &c, created), gated(&a, &d, Uuid::new_v4())],
            2, "dreaming-daemon", NOW,
        )
        .expect("write");

    assert_eq!(report.outcomes, vec![
        DreamedTunnelOutcome::Revived { tunnel_id: retired.to_string().to_uppercase() },
        DreamedTunnelOutcome::Created { tunnel_id: created.to_string().to_uppercase() },
        DreamedTunnelOutcome::BoundReached,
    ]);
    let revived_pair = pair(&coordinator, &handle, &a, &b);
    assert_eq!(revived_pair.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), vec![retired.to_string().to_uppercase()]);
    assert!(!revived_pair[0].is_retired());
    assert_eq!(
        pair(&coordinator, &handle, &a, &c).iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
        vec![created.to_string().to_uppercase()]
    );
    assert!(pair(&coordinator, &handle, &a, &d).is_empty());
}
