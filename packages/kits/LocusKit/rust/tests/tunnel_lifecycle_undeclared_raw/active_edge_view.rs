// codechi:test zit
//! The active-edge readers leave out undeclared-raw edges on both backends.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel::{Tunnel, TunnelReadDirection};
use locus_kit::tunnel_operational::TunnelKind;
use super::support::{UNDECLARED_RAWS, BACKENDS, tunnel, open_store};

/// The active-edge readers return only the declared active edge: `all_active_tunnels`,
/// `active_tunnels_touching` in both directions, and `active_tunnels_from_sources`.
/// The undeclared-raw edges are absent from each, and no read returns an error.
/// Runs on both backends.
#[test]
fn active_edge_view_excludes_undeclared_lifecycle_raws() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let open = open_store(backend);
        let store = &open.store;
        store
            .add_tunnel(&tunnel("active-0", 0, TunnelKind::References, Some("d-hub"), Some("d-x-0")))
            .unwrap();
        for raw in UNDECLARED_RAWS {
            let target = format!("d-x-{raw}");
            store
                .add_tunnel(&tunnel(&format!("raw-{raw}"), raw, TunnelKind::References, Some("d-hub"), Some(&target)))
                .unwrap();
        }

        let hub = vec!["d-hub".to_string()];
        let x5 = vec!["d-x-5".to_string()];
        let checks: Vec<(&str, Result<Vec<Tunnel>, LocusKitError>, Vec<&str>)> = vec![
            ("all_active_tunnels", store.all_active_tunnels(), vec!["active-0"]),
            (
                "active_tunnels_touching outgoing",
                store.active_tunnels_touching(&[TunnelKind::References], &hub, TunnelReadDirection::Outgoing),
                vec!["active-0"],
            ),
            (
                "active_tunnels_touching incoming d-x-5",
                store.active_tunnels_touching(&[TunnelKind::References], &x5, TunnelReadDirection::Incoming),
                vec![],
            ),
            ("active_tunnels_from_sources", store.active_tunnels_from_sources(&hub), vec!["active-0"]),
        ];
        for (name, read, expected) in checks {
            match read {
                Ok(tunnels) => {
                    let got: Vec<String> = tunnels.into_iter().map(|t| t.id).collect();
                    if got != expected {
                        failures.push(format!("{backend:?} {name}: expected {expected:?}, got {got:?}"));
                    }
                }
                Err(error) => failures.push(format!("{backend:?} {name}: returned error {error:?}")),
            }
        }
    }
    assert!(failures.is_empty(), "active-edge read mismatches:\n{}", failures.join("\n"));
}
