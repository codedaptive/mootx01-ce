use super::*;

impl FactExtractorModelStore {
    pub fn upsert(&self, row: &FactExtractorModelRow) -> Result<(), LocusKitError> {
        self.upsert_preserving_completed(row, false)
    }
    pub fn upsert_preserving_completed(&self, row: &FactExtractorModelRow, preserve_completed: bool) -> Result<(), LocusKitError> {
        validate(row)?;
        // One block, every write through the block's own handle (PERSISTENCEKIT_SPEC B-2a).
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let store = txn.row_store();
                let existing = store
                    .query(
                        T_MODELS,
                        Some(&StoragePredicate::Eq(
                            Column::new(T_MODELS, "recipe_id"),
                            TypedValue::Text(row.recipe_id.clone()),
                        )),
                        &[],
                        Some(1),
                        None,
                    )
                    .map_err(LocusKitError::Storage)?
                    .first()
                    .map(row_from)
                    .transpose()?;
                let invalidates_debt = existing.as_ref().map_or(row.is_active(), |previous| {
                    previous.provider_id != row.provider_id
                        || previous.model_id != row.model_id
                        || previous.model_version != row.model_version
                        || previous.schema_version != row.schema_version
                        || previous.is_active() != row.is_active()
                });

                if row.is_active() {
                    RegistryActiveBit::demote(store.as_ref(), T_MODELS, "recipe_id", FactExtractorModelRow::ACTIVE_FLAG)?;
                }

                let mut values = BTreeMap::new();
                values.insert("recipe_id".into(), TypedValue::Text(row.recipe_id.clone()));
                values.insert(
                    "provider_id".into(),
                    TypedValue::Text(row.provider_id.clone()),
                );
                values.insert("model_id".into(), TypedValue::Text(row.model_id.clone()));
                values.insert(
                    "model_version".into(),
                    TypedValue::Text(row.model_version.clone()),
                );
                values.insert(
                    "schema_version".into(),
                    TypedValue::Text(row.schema_version.clone()),
                );
                values.insert(
                    "extractor_kind".into(),
                    TypedValue::Text(row.extractor_kind.clone()),
                );
                values.insert(
                    "maximum_input_characters".into(),
                    TypedValue::Int(row.maximum_input_characters),
                );
                values.insert(
                    "maximum_facts_per_source".into(),
                    TypedValue::Int(row.maximum_facts_per_source),
                );
                values.insert("is_active".into(), TypedValue::Int(row.state_bitmap));
                store
                    .upsert(T_MODELS, values, &["recipe_id".into()])
                    .map_err(LocusKitError::Storage)?;
                if invalidates_debt && !preserve_completed {
                    clear_extraction_debt(store.as_ref())?;
                }
                Ok(())
            },
            LocusKitError::Storage,
        )
    }

    pub fn activate(&self, recipe_id: &str) -> Result<usize, LocusKitError> {
        self.activate_preserving_completed(recipe_id, false)
    }
    /// Explicit bounded upgrades keep served facts and completion flags intact.
    pub fn activate_preserving_completed(&self, recipe_id: &str, preserve_completed: bool) -> Result<usize, LocusKitError> {
        // One block, every write through the block's own handle (PERSISTENCEKIT_SPEC B-2a).
        let mut outcome = None;
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let store = txn.row_store();
                outcome = Some((|| {
                    RegistryActiveBit::activate(
                        store.as_ref(),
                        T_MODELS,
                        "recipe_id",
                        recipe_id,
                        FactExtractorModelRow::ACTIVE_FLAG,
                    )?;
                    if preserve_completed { Ok(0) } else { clear_extraction_debt(store.as_ref()) }
                })()?);
                Ok(())
            },
            LocusKitError::Storage,
        )?;
        Ok(outcome.expect("the block ran"))
    }
}

fn validate(row: &FactExtractorModelRow) -> Result<(), LocusKitError> {
    if row.recipe_id.is_empty()
        || row.provider_id.is_empty()
        || row.model_id.is_empty()
        || row.model_version.is_empty()
        || row.schema_version.is_empty()
        || row.extractor_kind.is_empty()
        || row.maximum_input_characters <= 0
        || row.maximum_facts_per_source <= 0
    {
        Err(LocusKitError::InvalidContent(
            "invalid FactExtractorModelRow".into(),
        ))
    } else {
        Ok(())
    }
}
