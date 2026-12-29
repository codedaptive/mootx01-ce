//! Association row encoding and decoding.
use super::*;

pub(super) fn association_values(a: &Association) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(a.id.clone()));
    m.insert(
        "sourceWing".to_string(),
        TypedValue::Text(a.source_wing.clone()),
    );
    m.insert(
        "sourceRoom".to_string(),
        TypedValue::Text(a.source_room.clone()),
    );
    m.insert(
        "sourceDrawerId".to_string(),
        a.source_drawer_id
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "targetWing".to_string(),
        TypedValue::Text(a.target_wing.clone()),
    );
    m.insert(
        "targetRoom".to_string(),
        TypedValue::Text(a.target_room.clone()),
    );
    m.insert(
        "targetDrawerId".to_string(),
        a.target_drawer_id
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert("label".to_string(), TypedValue::Text(a.label.clone()));
    m.insert("addedBy".to_string(), TypedValue::Text(a.added_by.clone()));
    m.insert("filedAt".to_string(), TypedValue::Timestamp(a.filed_at));
    m.insert(
        "tombstonedAt".to_string(),
        a.tombstoned_at
            .map(TypedValue::Timestamp)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "removedByBatch".to_string(),
        a.removed_by_batch
            .as_ref()
            .map(|s| TypedValue::Text(s.clone()))
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "udcCode".to_string(),
        TypedValue::Text(a.lattice_anchor.udc_code.clone()),
    );
    m.insert(
        "udcFacets".to_string(),
        a.lattice_anchor
            .udc_facets
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQID".to_string(),
        a.lattice_anchor
            .wikidata_qid
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQidsSecondary".to_string(),
        a.lattice_anchor
            .wikidata_qids_secondary
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "adjectiveBitmap".to_string(),
        TypedValue::Bitmap(a.adjective_bitmap),
    );
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(a.operational_bitmap),
    );
    m.insert(
        "provenanceBitmap".to_string(),
        TypedValue::Bitmap(a.provenance_bitmap),
    );
    m
}

pub(super) fn association_from_row(row: &StorageRow) -> Association {
    Association {
        id: string_value_of(row.get("id")),
        source_wing: string_value_of(row.get("sourceWing")),
        source_room: string_value_of(row.get("sourceRoom")),
        source_drawer_id: opt_string_value_of(row.get("sourceDrawerId")),
        target_wing: string_value_of(row.get("targetWing")),
        target_room: string_value_of(row.get("targetRoom")),
        target_drawer_id: opt_string_value_of(row.get("targetDrawerId")),
        label: string_value_of(row.get("label")),
        lattice_anchor: LatticeAnchor::new(
            string_value_of(row.get("udcCode")),
            opt_string_value_of(row.get("udcFacets")),
            opt_string_value_of(row.get("wikidataQID")),
            opt_string_value_of(row.get("wikidataQidsSecondary")),
        ),
        adjective_bitmap: i64_value_of(row.get("adjectiveBitmap")),
        operational_bitmap: i64_value_of(row.get("operationalBitmap")),
        provenance_bitmap: i64_value_of(row.get("provenanceBitmap")),
        added_by: string_value_of(row.get("addedBy")),
        filed_at: i64_value_of(row.get("filedAt")),
        tombstoned_at: opt_int_value_of(row.get("tombstonedAt")),
        removed_by_batch: opt_string_value_of(row.get("removedByBatch")),
    }
}
