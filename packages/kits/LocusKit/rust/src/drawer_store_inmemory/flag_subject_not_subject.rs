use super::stored_row_is_undecodable::stored_row_is_undecodable;
use super::*;

impl DrawerStoreCore {
    pub(super) fn flag_subject_not_subject(
        &self,
        ids: &[String],
        debt: &StoragePredicate,
    ) -> Result<(usize, Vec<String>), LocusKitError> {
        if ids.is_empty() {
            return Ok((0, Vec::new()));
        }
        let mut flagged = 0usize;
        let mut healthy = Vec::new();
        let mut failure = None;
        let transaction = self.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            let rows = txn.row_store();
            flagged = 0;
            healthy.clear();
            failure = None;
            for id in ids {
                let row_predicate = StoragePredicate::And(vec![
                    StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.clone())), // id-binding: stored-row key
                    debt.clone(),
                ]);
                match stored_row_is_undecodable(rows.as_ref(), &row_predicate) {
                    Ok(Some(true)) => {}
                    Ok(Some(false)) => {
                        healthy.push(id.clone());
                        continue;
                    }
                    Ok(None) => continue,
                    Err(LocusKitError::Storage(error)) => return Err(error),
                    Err(error) => {
                        failure = Some(error);
                        return Err(persistence_kit::StorageError::ConstraintViolation {
                            detail: "flag_subject_not_subject failed".to_string(),
                        });
                    }
                }
                let Some(row) = rows
                    .query_projected_skip_corrupt(T_DRAWERS, &["id", "operationalBitmap"], Some(&row_predicate), &[], Some(1), None)?
                    .0
                    .into_iter()
                    .next()
                else {
                    continue;
                };
                let current = i64_value_of(row.get("operationalBitmap"));
                flagged += rows.update(
                    T_DRAWERS,
                    BTreeMap::from([(
                        "operationalBitmap".to_string(),
                        TypedValue::Bitmap(current | DrawerFeatureFlags::SUBJECT_NOT_SUBJECT),
                    )]),
                    &row_predicate,
                )?;
            }
            Ok(())
        });
        if let Some(error) = failure {
            return Err(error);
        }
        transaction.map_err(LocusKitError::Storage)?;
        Ok((flagged, healthy))
    }
}
