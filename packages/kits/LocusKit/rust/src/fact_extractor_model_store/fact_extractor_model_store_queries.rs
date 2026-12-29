use super::*;

impl FactExtractorModelStore {
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }

    pub fn active(&self) -> Result<Option<FactExtractorModelRow>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_MODELS,
                Some(&StoragePredicate::BitmaskAll {
                    column: Column::new(T_MODELS, "is_active"),
                    mask: FactExtractorModelRow::ACTIVE_FLAG,
                }),
                &[OrderClause::new(
                    Column::new(T_MODELS, "recipe_id"),
                    OrderDirection::Ascending,
                )],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        rows.first().map(row_from).transpose()
    }

    pub fn all(&self) -> Result<Vec<FactExtractorModelRow>, LocusKitError> {
        self.storage
            .row_store()
            .query(
                T_MODELS,
                None,
                &[OrderClause::new(
                    Column::new(T_MODELS, "recipe_id"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?
            .iter()
            .map(row_from)
            .collect()
    }
}
