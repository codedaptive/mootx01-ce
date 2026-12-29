//! Source-catalog row encoding and decoding.
use super::*;

pub(super) fn source_catalog_values(entry: &SourceCatalogEntry) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(entry.id.clone()));
    m.insert("kind".to_string(), TypedValue::Int(entry.kind.raw_value()));
    m.insert("handle".to_string(), TypedValue::Text(entry.handle.clone()));
    m.insert(
        "addedBy".to_string(),
        TypedValue::Text(entry.added_by.clone()),
    );
    m.insert(
        "firstSeen".to_string(),
        TypedValue::Timestamp(entry.first_seen),
    );
    m.insert(
        "udcCode".to_string(),
        TypedValue::Text(entry.lattice_anchor.udc_code.clone()),
    );
    m.insert(
        "udcFacets".to_string(),
        entry
            .lattice_anchor
            .udc_facets
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQID".to_string(),
        entry
            .lattice_anchor
            .wikidata_qid
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQidsSecondary".to_string(),
        entry
            .lattice_anchor
            .wikidata_qids_secondary
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m
}

pub(super) fn source_catalog_from_row(row: &StorageRow) -> SourceCatalogEntry {
    SourceCatalogEntry {
        id: string_value_of(row.get("id")),
        kind: SourceKind::from_raw(i64_value_of(row.get("kind"))),
        handle: string_value_of(row.get("handle")),
        lattice_anchor: LatticeAnchor::new(
            string_value_of(row.get("udcCode")),
            opt_string_value_of(row.get("udcFacets")),
            opt_string_value_of(row.get("wikidataQID")),
            opt_string_value_of(row.get("wikidataQidsSecondary")),
        ),
        first_seen: i64_value_of(row.get("firstSeen")),
        added_by: string_value_of(row.get("addedBy")),
    }
}
