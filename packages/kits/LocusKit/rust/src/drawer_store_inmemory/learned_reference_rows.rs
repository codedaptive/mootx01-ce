//! Learned-reference row encoding and decoding.
use super::*;

pub(super) fn learned_reference_values(reference: &LearnedReference) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(reference.id.clone()));
    m.insert(
        "sourceCatalogID".to_string(),
        TypedValue::Text(reference.source_catalog_id.clone()),
    );
    m.insert(
        "handle".to_string(),
        TypedValue::Text(reference.handle.clone()),
    );
    m.insert(
        "addedBy".to_string(),
        TypedValue::Text(reference.added_by.clone()),
    );
    m.insert(
        "filedAt".to_string(),
        TypedValue::Timestamp(reference.filed_at),
    );
    m.insert(
        "tombstonedAt".to_string(),
        reference
            .tombstoned_at
            .map(TypedValue::Timestamp)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "removedByBatch".to_string(),
        reference
            .removed_by_batch
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "udcCode".to_string(),
        TypedValue::Text(reference.lattice_anchor.udc_code.clone()),
    );
    m.insert(
        "udcFacets".to_string(),
        reference
            .lattice_anchor
            .udc_facets
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQID".to_string(),
        reference
            .lattice_anchor
            .wikidata_qid
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQidsSecondary".to_string(),
        reference
            .lattice_anchor
            .wikidata_qids_secondary
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "adjectiveBitmap".to_string(),
        TypedValue::Bitmap(reference.adjective_bitmap),
    );
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(reference.operational_bitmap),
    );
    m.insert(
        "provenanceBitmap".to_string(),
        TypedValue::Bitmap(reference.provenance_bitmap),
    );
    m
}

pub(super) fn learned_reference_from_row(row: &StorageRow) -> LearnedReference {
    LearnedReference {
        id: string_value_of(row.get("id")),
        source_catalog_id: string_value_of(row.get("sourceCatalogID")),
        handle: string_value_of(row.get("handle")),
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
