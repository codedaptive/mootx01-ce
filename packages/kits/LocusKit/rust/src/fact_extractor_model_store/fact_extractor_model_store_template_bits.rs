use super::*;

/// `ext` key holding the recorded template-to-bit table (ADR-037).
const TEMPLATE_BITS_KEY: &str = "template_bits";
/// Highest template bit; bit 63 of the i64 mask is the sign bit.
const MAXIMUM_TEMPLATE_BIT: i64 = 62;

impl FactExtractorModelStore {
    /// Records the template-to-bit table of the library `recipe_id` was
    /// activated with (ADR-037) in the row's `ext` column as
    /// `{"template_bits": {...}}`, keys sorted, preserving any other `ext`
    /// keys. The table is MERGED into what the row already recorded: a recipe
    /// re-activated with a library that dropped a template keeps that retired
    /// template's bit on record, so no later library can hand it to another
    /// template. `upsert` and `activate` never write `ext`, so a record
    /// survives re-registration. Fails when the row is missing, a bit is
    /// outside 0–62, or the merge would give a recorded template another bit
    /// or a recorded bit to another template.
    pub fn record_template_bits(&self, recipe_id: &str, bits: &BTreeMap<String, i64>) -> Result<(), LocusKitError> {
        if bits.values().any(|bit| !(0..=MAXIMUM_TEMPLATE_BIT).contains(bit)) {
            return Err(LocusKitError::InvalidContent(format!("template bit outside 0..={MAXIMUM_TEMPLATE_BIT}")));
        }
        let target = StoragePredicate::Eq(Column::new(T_MODELS, "recipe_id"), TypedValue::Text(recipe_id.to_string()));
        // One block, every write through the block's own handle (PERSISTENCEKIT_SPEC B-2a).
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let store = txn.row_store();
                let rows = store
                    .query_projected(T_MODELS, &["recipe_id", "ext"], Some(&target), &[], Some(1), None)
                    .map_err(LocusKitError::Storage)?;
                let Some(row) = rows.first() else {
                    return Err(LocusKitError::InvalidContent(format!(
                        "fact_extractor_models has no row for recipe_id {recipe_id}"
                    )));
                };
                let mut ext = ext_object(row.get("ext"))?;
                let mut merged = recorded_table(&ext)?;
                for (template, bit) in bits {
                    if let Some(recorded) = merged.get(template) {
                        if recorded != bit {
                            return Err(LocusKitError::InvalidContent(format!("template {template} is recorded with bit {recorded}, not {bit}")));
                        }
                    }
                    if let Some((holder, _)) = merged.iter().find(|(name, held)| *held == bit && *name != template) {
                        return Err(LocusKitError::InvalidContent(format!("template bit {bit} is recorded for {holder}, not {template}")));
                    }
                    merged.insert(template.clone(), *bit);
                }
                ext.insert(TEMPLATE_BITS_KEY.to_string(), serde_json::to_value(&merged).map_err(|e| LocusKitError::InvalidContent(e.to_string()))?);
                // Sorted keys at both levels, like Swift's `.sortedKeys`: the outer
                // object goes through a BTreeMap because serde_json's Map keeps
                // insertion order when another crate in the build enables
                // `preserve_order`; the table itself is a BTreeMap already.
                let sorted: BTreeMap<String, serde_json::Value> = ext.into_iter().collect();
                let bytes = serde_json::to_vec(&sorted).map_err(|e| LocusKitError::InvalidContent(e.to_string()))?;
                let mut values = BTreeMap::new();
                values.insert("ext".to_string(), TypedValue::Json(bytes));
                store.update(T_MODELS, values, &target).map_err(LocusKitError::Storage)?;
                Ok(())
            },
            LocusKitError::Storage,
        )
    }

    /// The estate's record of template bits in use: the union of every row's
    /// recorded table. Rows with no record contribute nothing. Fails when two
    /// rows give one template different bits or one bit to two templates,
    /// which the activation check never records.
    pub fn recorded_template_bits(&self) -> Result<BTreeMap<String, i64>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query_projected(
                T_MODELS,
                &["recipe_id", "ext"],
                None,
                &[OrderClause::new(Column::new(T_MODELS, "recipe_id"), OrderDirection::Ascending)],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let mut union: BTreeMap<String, i64> = BTreeMap::new();
        let mut holder: BTreeMap<i64, String> = BTreeMap::new();
        for row in &rows {
            let table = recorded_table(&ext_object(row.get("ext"))?)?;
            for (template, bit) in table {
                if let Some(known) = union.get(&template) {
                    if *known != bit {
                        return Err(LocusKitError::InvalidContent(format!(
                            "recorded template bits disagree for {template}: {known} and {bit}")));
                    }
                }
                if let Some(owner) = holder.get(&bit) {
                    if *owner != template {
                        return Err(LocusKitError::InvalidContent(format!(
                            "recorded template bit {bit} is held by {owner} and {template}")));
                    }
                }
                holder.insert(bit, template.clone());
                union.insert(template, bit);
            }
        }
        Ok(union)
    }
}

/// The recorded table in a decoded `ext` object; absent reads as empty.
fn recorded_table(ext: &serde_json::Map<String, serde_json::Value>) -> Result<BTreeMap<String, i64>, LocusKitError> {
    let Some(recorded) = ext.get(TEMPLATE_BITS_KEY) else { return Ok(BTreeMap::new()) };
    serde_json::from_value(recorded.clone()).map_err(|_| {
        LocusKitError::InvalidContent("fact_extractor_models ext template_bits is not a template-to-bit object".into())
    })
}

/// Decodes `ext` as a JSON object; NULL reads as empty. The column is declared
/// JSON, and SQLite hands JSON back as bytes or text.
fn ext_object(value: Option<&TypedValue>) -> Result<serde_json::Map<String, serde_json::Value>, LocusKitError> {
    let bytes: Vec<u8> = match value {
        None | Some(TypedValue::Null) => return Ok(serde_json::Map::new()),
        Some(TypedValue::Json(bytes)) | Some(TypedValue::Blob(bytes)) => bytes.clone(),
        Some(TypedValue::Text(text)) => text.as_bytes().to_vec(),
        Some(_) => return Err(LocusKitError::InvalidContent("fact_extractor_models ext is not JSON".into())),
    };
    match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(serde_json::Value::Object(map)) => Ok(map),
        _ => Err(LocusKitError::InvalidContent("fact_extractor_models ext is not a JSON object".into())),
    }
}
