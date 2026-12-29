use super::*;

impl SensitivityFilteredStorage {
    pub fn new(base: Arc<dyn Storage>, ceiling: AdjectiveSensitivity, now: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        Self::over(Arc::new(InboundSyncStorage::new(base, now)), ceiling)
    }

    /// The ceiling over an existing inbound seam, so the seam's rules run once.
    /// A Rust `Arc<dyn Storage>` cannot be inspected for the seam, so this
    /// constructor takes it explicitly.
    pub fn over(seam: Arc<InboundSyncStorage>, ceiling: AdjectiveSensitivity) -> Self {
        Self {
            base: seam,
            ceiling: Arc::new(AtomicI64::new(ceiling.raw_value())),
            retractions: Arc::new(Mutex::new(RetractionHub::default())),
        }
    }

    /// The current ceiling applied to inbound sync and outbound events.
    pub fn sync_ceiling(&self) -> AdjectiveSensitivity {
        AdjectiveSensitivity::from_raw(self.ceiling.load(Ordering::Acquire))
    }

    /// Store the ceiling first, then retract every above-ceiling row in table
    /// and query order. Errors leave the ceiling and earlier tombstones intact.
    pub fn retract_and_lower_ceiling(
        &self,
        new_ceiling: AdjectiveSensitivity,
        tables: &[&str],
    ) -> Result<(), SensitivityRetractionError> {
        self.ceiling.store(new_ceiling.raw_value(), Ordering::Release);
        let rows = self.base.row_store();
        for table in tables {
            for row in rows.query(table, None, &[], None, None).map_err(SensitivityRetractionError::Storage)? {
                if !exceeds_ceiling(&row.values, new_ceiling) {
                    continue;
                }
                let key = match row.values.get("id") {
                    Some(TypedValue::Uuid(key)) => *key,
                    Some(TypedValue::Text(id)) if !id.is_empty() => deterministic_row_key(id),
                    _ => return Err(SensitivityRetractionError::MissingRowIdentifier { table: table.to_string() }),
                };
                self.retractions.lock().unwrap_or_else(|poison| poison.into_inner()).emit(table, key)?;
            }
        }
        Ok(())
    }
}
