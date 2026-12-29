//! Tunnel stamp-and-check and tunnel row encoding.
use super::*;

/// The one tunnel stamp-and-check every tunnel writer uses (LOCUSKIT_SPEC §
/// FACT_SOURCE_REGRADE, Receiver, The local tunnel writers): `add_tunnel`, the supersession cascade
/// (`add_drawer_with_cascade`, `capture_in`), the atomic conflict proposal,
/// consolidation, the fold-in, and the restamp `stamp_tunnel_adjective_bitmap`.
///
/// 1. The caller's `adjective_bitmap` must be one a row may hold
///    ([`crate::fact_source_regrade::unfileable_access`]): a
///    tier sensitivity, a declared trust raw 0-6, never secret with public.
///    So the caller's tier is always one of the four.
/// 2. Each named endpoint drawer is read through `row_store` (the shared
///    store, or an open transaction's own rows, so a writer inside a
///    transaction sees its own earlier writes) and its bits 6-11 are decoded
///    UP ([`crate::adjectives::AdjectiveSensitivity::from_raw_upward`]): an off-tier endpoint is
///    never read as normal. A named drawer that is not held adds nothing.
/// 3. Bits 6-11 store the highest of the caller's tier and the endpoint
///    tiers (sensitivity ceiling #57): the derived tier is a floor, never a
///    replacement, so a secret tunnel to an elevated drawer stays secret.
///    Every other bit is the caller's. A room-level tunnel (no endpoint
///    drawer) keeps the caller's bitmap.
/// 4. The stamped bitmap is checked again, so a public tunnel to a secret
///    drawer is refused (I-22).
///
/// A refusal is `LocusKitError::InvalidContent` naming the field, never the
/// value, and the caller writes nothing. Returns the tunnel to store.
pub(super) fn stamped_tunnel(row_store: &dyn RowStore, tunnel: &Tunnel) -> Result<Tunnel, LocusKitError> {
    use crate::adjectives::AdjectiveSensitivity;
    if let Some(detail) = crate::fact_source_regrade::unfileable_access(tunnel.adjective_bitmap) {
        return Err(LocusKitError::InvalidContent(detail.to_string()));
    }
    let mut stamped = tunnel.clone();
    let mut tier = bit_field::extract_field(tunnel.adjective_bitmap, 6, 6);
    for endpoint in [&tunnel.source_drawer_id, &tunnel.target_drawer_id].into_iter().flatten() {
        let rows = row_store
            .query_projected(
                T_DRAWERS,
                &["id", "adjectiveBitmap"],
                Some(&text_id_eq(Column::new(T_DRAWERS, "id"), endpoint)),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        if let Some(row) = preferred_row(&rows, "id", endpoint) {
            let raw = bit_field::extract_field(i64_value_of(row.get("adjectiveBitmap")), 6, 6);
            tier = tier.max(AdjectiveSensitivity::from_raw_upward(raw).raw_value());
        }
    }
    stamped.adjective_bitmap = bit_field::write_field(tier, tunnel.adjective_bitmap, 6, 6);
    if let Some(detail) = crate::fact_source_regrade::unfileable_access(stamped.adjective_bitmap) {
        return Err(LocusKitError::InvalidContent(detail.to_string()));
    }
    Ok(stamped)
}

pub(super) fn tunnel_values(t: &Tunnel) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(t.id.clone()));
    m.insert(
        "sourceWing".to_string(),
        TypedValue::Text(t.source_wing.clone()),
    );
    m.insert(
        "sourceRoom".to_string(),
        TypedValue::Text(t.source_room.clone()),
    );
    m.insert(
        "sourceDrawerId".to_string(),
        t.source_drawer_id
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "targetWing".to_string(),
        TypedValue::Text(t.target_wing.clone()),
    );
    m.insert(
        "targetRoom".to_string(),
        TypedValue::Text(t.target_room.clone()),
    );
    m.insert(
        "targetDrawerId".to_string(),
        t.target_drawer_id
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert("label".to_string(), TypedValue::Text(t.label.clone()));
    m.insert("addedBy".to_string(), TypedValue::Text(t.added_by.clone()));
    m.insert("filedAt".to_string(), TypedValue::Timestamp(t.filed_at));
    m.insert(
        "tombstonedAt".to_string(),
        t.tombstoned_at
            .map(TypedValue::Timestamp)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "removedByBatch".to_string(),
        t.removed_by_batch
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert("kind_id".to_string(), TypedValue::Int(t.kind.raw_value()));
    m.insert(
        "adjectiveBitmap".to_string(),
        TypedValue::Bitmap(t.adjective_bitmap),
    );
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(t.operational_bitmap),
    );
    m.insert(
        "provenanceBitmap".to_string(),
        TypedValue::Bitmap(t.provenance_bitmap),
    );
    m.insert(
        "order_key".to_string(),
        t.order_key
            .map(TypedValue::Float)
            .unwrap_or(TypedValue::Null),
    );
    // Forward-compat JSON slot. Bound as Json bytes; the SQLite backend
    // stores json columns as BLOB.
    m.insert(
        "ext".to_string(),
        t.ext
            .as_ref()
            .map(|s| TypedValue::Json(s.as_bytes().to_vec()))
            .unwrap_or(TypedValue::Null),
    );
    m
}
