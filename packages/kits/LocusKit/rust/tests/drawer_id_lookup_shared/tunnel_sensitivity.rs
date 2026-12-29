// codechi:test zit
//! A new tunnel inherits the endpoint tier under the other spelling.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::tunnel_operational::TunnelKind;

use super::support::{VECTOR_LOWER, VECTOR_UPPER, SECOND_UPPER, each_backend, lookup, plant_with, tunnel, tid};

// MARK: - 6. Tunnel sensitivity

/// A tunnel whose source is the other spelling of a drawer inherits that drawer's sensitivity tier.
#[test]
fn add_tunnel_inherits_endpoint_tier_other_spelling() {
    each_backend("add_tunnel_inherits_endpoint_tier_other_spelling", |backend| {
        let h = lookup(backend);
        plant_with(&h, VECTOR_LOWER, "note", AdjectiveSensitivity::Restricted, "001", None);
        let id = tid("tier-tunnel");
        h.store.add_tunnel(&tunnel(&id, Some(VECTOR_UPPER), Some(SECOND_UPPER), TunnelKind::References, 10, None))
            .expect("add tunnel");
        let stored = h.store.get_tunnel(&id).ok().flatten();
        let tier = stored.map(|t| (t.adjective_bitmap >> 6) & 0x3f);
        assert_eq!(tier, Some(AdjectiveSensitivity::Restricted.raw_value()),
                   "{backend:?}: the tunnel carries the lowercase-stored endpoint's tier");
    });
}
