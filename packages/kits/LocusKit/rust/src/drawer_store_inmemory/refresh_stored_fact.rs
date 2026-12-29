//! `DrawerStoreCore` fact refresh and vague-representation marking.
use super::*;

impl DrawerStoreCore {
    /// Read and OR bit 21 through the caller's transaction, preserving every
    /// other bit and returning `DrawerNotFound` for a missing constituent.
    pub(super) fn mark_represented_by_vague_in(
        &self,
        txn: &dyn persistence_kit::storage::StorageTransaction,
        constituent_ids: &[&str],
    ) -> Result<(), LocusKitError> {
        let rows = txn.row_store();
        for &cid in constituent_ids {
            let predicate = text_id_eq(Column::new(T_DRAWERS, "id"), cid);
            let candidates = rows.query(T_DRAWERS, Some(&predicate), &[], None, None)
                .map_err(LocusKitError::Storage)?;
            let row = preferred_row(&candidates, "id", cid)
                .ok_or_else(|| LocusKitError::DrawerNotFound { id: cid.to_string() })?;
            let predicate = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            let current = i64_value_of(row.get("operationalBitmap"));
            rows.update(T_DRAWERS,
                BTreeMap::from([("operationalBitmap".to_string(),
                    TypedValue::Bitmap(current | DrawerFeatureFlags::REPRESENTED_BY_VAGUE))]),
                &predicate)
                .map_err(LocusKitError::Storage)?;
        }
        Ok(())
    }

    /// Refreshes one stored, refreshable machine fact in place from `fact`,
    /// inside the caller's transaction. Writes only
    /// the columns that differ among the refresh set: operational bits 0-12 and
    /// 16 (`KGFact::EXTRACTION_AXES_MASK`), the extractor provider, model and
    /// version, the extraction schema version, the four evidence offsets, the
    /// search projection and its version and the template mask; plus the
    /// canonical value when `canonical` differs from the stored one. The id, the
    /// claim, the adjective and provenance bitmaps, `addedBy`, `filedAt`,
    /// operational bits 13, 14, 15 (the review state) and 17-62 are never
    /// written; the marker and binding move with
    /// `FactDerivationBindingStore::publish`, which the caller runs. Any change,
    /// the move to `result_id` included, appends one audit event (verb mutate,
    /// no field writes, the prior operational bitmap masked to the extraction
    /// axes) with `refresh_reason`. Returns whether it wrote; a gate refusal is
    /// `InvalidContent`, a storage failure `Storage`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn refresh_stored_fact(&self, row: &StorageRow, fact: &KGFact, result_id: Option<&str>,
        canonical: Option<&crate::fact_query::KGFactCanonicalValue>,
        txn: &dyn persistence_kit::storage::StorageTransaction, stamp: substrate_types::hlc::HLC,
        anchor: substrate_lib::verbs::LatticeAnchor, actor: &str) -> Result<bool, LocusKitError> {
        let rs = txn.row_store();
        let id = string_value_of(row.get("id"));
        let stored_op = i64_value_of(row.get("operationalBitmap"));
        let mask = KGFact::EXTRACTION_AXES_MASK;
        let refreshed_op = (stored_op & !mask) | (fact.operational_bitmap & mask);
        let mut values = BTreeMap::new();
        if refreshed_op != stored_op { values.insert("operationalBitmap".to_string(), TypedValue::Bitmap(refreshed_op)); }
        for (column, value) in [("extractorProviderID", &fact.extractor_provider_id),
                                ("extractorModelID", &fact.extractor_model_id),
                                ("extractorModelVersion", &fact.extractor_model_version),
                                ("extractionSchemaVersion", &fact.extraction_schema_version),
                                ("searchProjection", &fact.search_projection),
                                ("searchProjectionVersion", &fact.search_projection_version)] {
            if &string_value_of(row.get(column)) != value { values.insert(column.to_string(), TypedValue::Text(value.clone())); }
        }
        for (column, value) in [("evidenceStart", fact.evidence_start), ("evidenceEnd", fact.evidence_end),
                                ("evidenceStartUTF8Byte", fact.evidence_start_utf8_byte),
                                ("evidenceEndUTF8Byte", fact.evidence_end_utf8_byte)] {
            if i64_value_of(row.get(column)) != value { values.insert(column.to_string(), TypedValue::Int(value)); }
        }
        if i64_value_of(row.get("template_bitmap")) != fact.template_bitmap {
            values.insert("template_bitmap".to_string(), TypedValue::Bitmap(fact.template_bitmap));
        }
        // A move to `result_id` is due when the marker or the binding names
        // another result: on a peer the two can arrive from different refresh
        // generations (each table syncs on its own, first arrival wins).
        // The result the row moves from: the marker, or, when the marker
        // already names `result_id`, the stale binding being repaired.
        let mut previous_result = string_value_of(row.get("derivation_result_id"));
        let rebinds = match result_id {
            Some(result) => {
                let binding = rs.query("fact_derivation_bindings", Some(&StoragePredicate::Eq(
                    Column::new("fact_derivation_bindings", "id"), TypedValue::Text(id.clone()))), &[], Some(1), None)
                    .map_err(LocusKitError::Storage)?;
                let bound = binding.first().map(|binding| string_value_of(binding.get("result_id"))).unwrap_or_default();
                let moves = previous_result != result || bound != result;
                if previous_result == result { previous_result = bound; }
                moves
            }
            None => false,
        };
        let canonical_changed = match canonical {
            Some(canonical) => crate::fact_enumeration::FactCanonicalValueStore::values(rs.as_ref(), std::slice::from_ref(&id))
                .map_err(|error| LocusKitError::Storage(persistence_kit::StorageError::InvalidQuery { detail: error.to_string() }))?
                .get(&id) != Some(canonical),
            None => false,
        };
        if values.is_empty() && !rebinds && !canonical_changed { return Ok(false); }
        if !values.is_empty() {
            rs.update(T_KG_FACTS, values, &StoragePredicate::Eq(Column::new(T_KG_FACTS, "id"), TypedValue::Text(id.clone())))
                .map_err(LocusKitError::Storage)?;
        }
        if let (true, Some(canonical)) = (canonical_changed, canonical) {
            // `insert` upserts on the fact id.
            crate::fact_enumeration::FactCanonicalValueStore::insert(rs.as_ref(), &id, canonical)
                .map_err(LocusKitError::Storage)?;
        }
        let event = audit_gate::admit(self.estate_uuid.as_u128(),
            substrate_lib::verbs::RowId(persistence_kit::row_key_derivation::deterministic_row_key(&id).as_u128()),
            substrate_lib::verbs::NounType::KGFact, RowVerb::Mutate,
            Some(BitmapFields { adjective: i64_value_of(row.get("adjectiveBitmap")) as u64,
                operational: (stored_op & mask) as u64,
                provenance: i64_value_of(row.get("provenanceBitmap")) as u64 }), Some(anchor),
            &[], anchor, &self.vocabulary, stamp, actor,
            None, Some(refresh_reason(row, fact, stored_op, refreshed_op, &previous_result, result_id)))
            .map_err(|v| LocusKitError::InvalidContent(format!("{}: {}", crate::drawer_store::FACT_REFRESH_GATE_REFUSAL, v)))?;
        txn.audit_log().append(pk_audit_event_from(&event)).map_err(LocusKitError::Storage)?;
        Ok(true)
    }
}
