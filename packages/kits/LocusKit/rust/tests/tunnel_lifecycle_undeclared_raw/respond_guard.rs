// codechi:test zit
//! `respond_to_tunnel` refuses an undeclared raw and leaves the bitmap as stored.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel_operational::TunnelKind;
use super::support::{NOW, UNDECLARED_RAWS, BACKENDS, tunnel, open_store};

/// `respond_to_tunnel` accepts only a proposed tunnel. For an undeclared raw (4-7) the
/// tunnel decodes to `Withdrawn`, so the call returns `InvalidContent`, and the stored
/// bitmap still carries the raw bits afterwards. Runs on both backends.
#[test]
fn respond_to_tunnel_guard_refuses_undeclared_lifecycle_raw() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let open = open_store(backend);
        for raw in UNDECLARED_RAWS {
            let id = format!("guard-{raw}");
            open.store
                .add_tunnel(&tunnel(&id, raw, TunnelKind::References, None, None))
                .unwrap();
            match open.store.respond_to_tunnel(&id, true, "test", None, NOW) {
                Err(LocusKitError::InvalidContent(_)) => {}
                other => failures.push(format!("{backend:?} raw {raw}: expected InvalidContent, got {other:?}")),
            }
            let stored_bitmap = open.store.get_tunnel(&id).unwrap().map(|t| t.operational_bitmap);
            if stored_bitmap != Some(raw << 3) {
                failures.push(format!("{backend:?} raw {raw}: stored bitmap is now {stored_bitmap:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "respond_to_tunnel guard mismatches:\n{}", failures.join("\n"));
}
