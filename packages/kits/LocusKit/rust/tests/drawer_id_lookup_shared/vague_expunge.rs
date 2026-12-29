// codechi:test rit
//! A vague expunge clears every constituent spelling.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::types::TypedValue;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, BACKENDS, Lookup, lookup, plant, tunnel, set_column, tid, Checks, operational};

/// Sets `mask` in the operational bitmap of the drawer row stored under exactly the text `id`.
fn set_operational_bits(h: &Lookup, id: &str, mask: i64) {
    set_column(h, "drawers", "id", id, "operationalBitmap", TypedValue::Bitmap(operational(h, id) | mask));
}

/// Expunging a vague drawer clears represented-by-vague on both physical constituent copies in
/// the fixture, although its single consolidation edge names only the uppercase copy.
#[test]
fn vague_expunge_clears_all_constituent_spellings() {
    let mut checks = Checks::default();
    for backend in BACKENDS {
        let h = lookup(backend);
        let vague = tid("vague-parent");
        plant(&h, &vague);
        set_operational_bits(&h, &vague, DrawerFeatureFlags::IS_VAGUE);
        plant(&h, VECTOR_UPPER);
        plant(&h, VECTOR_LOWER);
        set_operational_bits(&h, VECTOR_UPPER, DrawerFeatureFlags::REPRESENTED_BY_VAGUE);
        set_operational_bits(&h, VECTOR_LOWER, DrawerFeatureFlags::REPRESENTED_BY_VAGUE);
        let mut edge = tunnel(&tid("consolidated-edge"), Some(vague.as_str()), Some(VECTOR_UPPER), TunnelKind::References, 10, None);
        edge.label = "_consolidated_from".to_string();
        h.store.add_tunnel(&edge).expect("add consolidation edge");
        let expunged = h.store.expunge_gated(&vague, "test", None, NOW + 300_000, true,
                                             AdjectiveSensitivity::Secret, false);
        checks.check(expunged.is_ok(), format!("{backend:?}: the vague drawer's expunge succeeds"));
        for spelling in [VECTOR_UPPER, VECTOR_LOWER] {
            checks.check(operational(&h, spelling) & DrawerFeatureFlags::REPRESENTED_BY_VAGUE == 0,
                         format!("{backend:?} {spelling}: the expunge clears the represented-by-vague bit"));
        }
    }
    checks.finish("vague_expunge_clears_all_constituent_spellings");
}
