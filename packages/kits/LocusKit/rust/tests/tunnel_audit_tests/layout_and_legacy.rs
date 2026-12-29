// codechi:test zit
//! The private tunnel layout and reserved-bit refusals, and the legacy snapshot.

use locus_kit::error::LocusKitError;
use locus_kit::tunnel_operational::{TunnelDirection, TunnelLifecycle, TunnelOriginClass, TunnelStrength};
use super::support::{NOW, BACKENDS, open, tunnel, audit_of};

/// The private tunnel vocabulary: a declared layout is accepted and stored whole, and
/// the audit event carries the same bits. A raw outside a field's declared set, or a
/// bit no field owns, is refused as InvalidContent with nothing written.
#[test]
fn tunnel_layout_and_reserved_insert_refusal() {
    // direction Hub (3), lifecycle Proposed (1), origin Imported (2), strength
    // LoadBearing (6), has_inverse, endorsed, contested; provenance dreamed (bit 0).
    let declared_operational: i64 = 3 | (1 << 3) | (2 << 6) | (6 << 9) | (1 << 12) | (1 << 14) | (1 << 15);
    let declared_provenance: i64 = 1;
    for backend in BACKENDS {
        let open = open(backend);
        let mut declared = tunnel("layout");
        declared.operational_bitmap = declared_operational;
        declared.provenance_bitmap = declared_provenance;
        let stored = open
            .store
            .add_tunnel_audited(&declared, "filer-a", NOW + 1)
            .unwrap_or_else(|e| panic!("{backend:?}: declared layout refused: {e:?}"));
        assert_eq!(stored.operational_bitmap, declared_operational, "{backend:?}: no bit lost");
        assert_eq!(stored.provenance_bitmap, declared_provenance, "{backend:?}: no provenance bit lost");
        assert_eq!(stored.direction(), TunnelDirection::Hub, "{backend:?}: direction");
        assert_eq!(stored.lifecycle(), TunnelLifecycle::Proposed, "{backend:?}: lifecycle");
        assert_eq!(stored.origin_class(), TunnelOriginClass::Imported, "{backend:?}: origin");
        assert_eq!(stored.strength(), TunnelStrength::LoadBearing, "{backend:?}: strength");
        assert!(stored.has_inverse() && stored.is_endorsed() && stored.is_contested(), "{backend:?}: flags");
        assert!(stored.is_dreamed(), "{backend:?}: dreamed provenance");

        let events = audit_of(open.store.as_ref(), "layout");
        assert_eq!(events[0].after_operational, declared_operational, "{backend:?}: event keeps the layout");
        assert_eq!(events[0].after_provenance, declared_provenance, "{backend:?}: event keeps provenance");
    }

    // (label, adjective, operational, provenance, expected text, prefix only)
    let gate = "Tunnel capture rejected by gate: ";
    let undeclared = "Tunnel bitmap contains undeclared fields";
    let refused = [
        ("direction raw 4", 0, 4, 0, gate, true),
        ("lifecycle raw 4", 0, 4 << 3, 0, gate, true),
        ("origin raw 5", 0, 5 << 6, 0, gate, true),
        ("strength raw 1", 0, 1 << 9, 0, gate, true),
        ("operational bit 16", 0, 1 << 16, 0, undeclared, false),
        ("operational bit 40", 0, 1 << 40, 0, undeclared, false),
        ("provenance bit 1", 0, 0, 1 << 1, undeclared, false),
        ("provenance bit 20", 0, 0, 1 << 20, undeclared, false),
        ("sensitivity raw 8", 8 << 6, 0, 0, "adjectiveBitmap: the sensitivity field (bits 6-11) is not one of the four tiers", false),
        ("trust raw 7", 7 << 18, 0, 0, "adjectiveBitmap: the trust field (bits 18-23) is not one of the declared trust values", false),
        ("adjective bit 28", 1 << 28, 0, 0, undeclared, false),
        ("direction raw 4 and operational bit 16", 0, 4 | (1 << 16), 0, gate, true),
    ];
    for backend in BACKENDS {
        let open = open(backend);
        for (index, &(label, adjective, operational, provenance, expected, prefix_only)) in refused.iter().enumerate() {
            let id = format!("refused-{index}");
            let mut t = tunnel(&id);
            t.adjective_bitmap = adjective;
            t.operational_bitmap = operational;
            t.provenance_bitmap = provenance;
            match open.store.add_tunnel_audited(&t, "filer-a", NOW + 1) {
                Err(LocusKitError::InvalidContent(detail)) if prefix_only => {
                    assert!(detail.starts_with(expected), "{backend:?} {label}: expected prefix {expected:?}, got {detail:?}");
                }
                Err(LocusKitError::InvalidContent(detail)) => assert_eq!(detail, expected, "{backend:?} {label}"),
                other => panic!("{backend:?} {label}: refused as InvalidContent, got {other:?}"),
            }
            assert!(open.store.get_tunnel(&id).unwrap().is_none(), "{backend:?} {label}: nothing written");
            assert!(audit_of(open.store.as_ref(), &id).is_empty(), "{backend:?} {label}: no event");
        }
    }
}

/// A legacy row with an undeclared lifecycle raw and reserved bits is preserved by the
/// unretire: the write clears bit 13 against the full stored snapshot and nothing else.
#[test]
fn legacy_snapshot_preserved() {
    let legacy_operational: i64 = (5 << 3) | (1 << 13) | (1 << 20);
    let legacy_provenance: i64 = (1 << 3) | 1;
    for backend in BACKENDS {
        let open = open(backend);
        let mut legacy = tunnel("legacy");
        legacy.operational_bitmap = legacy_operational;
        legacy.provenance_bitmap = legacy_provenance;
        open.store.add_tunnel(&legacy).unwrap();

        let restored = open
            .store
            .unretire_tunnel_audited("legacy", "reviewer", NOW + 5)
            .unwrap_or_else(|e| panic!("{backend:?}: unretire of a legacy row refused: {e:?}"));
        let expected_operational = (5 << 3) | (1 << 20);
        assert_eq!(restored.operational_bitmap, expected_operational, "{backend:?}: only bit 13 cleared");
        assert_eq!(restored.provenance_bitmap, legacy_provenance, "{backend:?}: provenance kept");
        let stored = open.store.get_tunnel("legacy").unwrap().unwrap();
        assert_eq!(stored.operational_bitmap, expected_operational, "{backend:?}: stored bits kept");
        assert_eq!(stored.provenance_bitmap, legacy_provenance, "{backend:?}: stored provenance kept");

        let events = audit_of(open.store.as_ref(), "legacy");
        assert_eq!(events.len(), 1, "{backend:?}: the legacy insert wrote no event");
        assert_eq!(events[0].verb, "mutate", "{backend:?}: unretire is a mutate");
        assert_eq!(events[0].before_operational, Some(legacy_operational), "{backend:?}: before is the full row");
        assert_eq!(events[0].after_operational, expected_operational, "{backend:?}: after is the full row");
        assert_eq!(events[0].before_provenance, Some(legacy_provenance), "{backend:?}: before provenance");
        assert_eq!(events[0].after_provenance, legacy_provenance, "{backend:?}: after provenance");
    }
}
