use super::*;

impl Estate {
    /// Hydrate optional payloads only for caller-authorized fact IDs.
    pub fn canonical_fact_values(&self, fact_ids: &[String]) -> Result<BTreeMap<String,KGFactCanonicalValue>, crate::error::LocusKitError> {
        if fact_ids.is_empty() { return Ok(BTreeMap::new()); }
        let Some(storage)=self.store.storage() else { return Ok(BTreeMap::new()); };
        if storage.current_schema_version_for("LocusKitCanonicalFactValues").map_err(crate::error::LocusKitError::Storage)? == 0 { return Ok(BTreeMap::new()); }
        crate::fact_enumeration::FactCanonicalValueStore::values(storage.row_store().as_ref(),fact_ids)
    }
}
