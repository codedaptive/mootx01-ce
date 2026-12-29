// chunk_reads.rs: the chunk reads by id and by source.

use super::{decode_chunk, BundleStore};
use crate::chunk::Chunk;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, OrderClause, OrderDirection, StoragePredicate, TypedValue};
use substrate_types::AsOfCoordinate;
use uuid::Uuid;

impl BundleStore {
    pub fn get(&self, id: Uuid, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Option<Chunk>> {
        let predicate = StoragePredicate::Eq(Column::new("chunks", "id"), TypedValue::Uuid(id));
        let rows = self
            .storage
            .row_store()
            .query_as_of("chunks", Some(&predicate), &[], Some(1), None, as_of)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        match rows.first() {
            None => Ok(None),
            Some(row) => Ok(decode_chunk(row)),
        }
    }

    pub fn get_many(&self, ids: &[Uuid], as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Vec<Chunk>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        // Distinct ids, read IN_LIST_CHUNK_SIZE per statement: a longer list
        // exceeds SQLite's bound-variable ceiling in one statement.
        let mut seen = std::collections::HashSet::new();
        let values: Vec<TypedValue> = ids
            .iter()
            .filter(|u| seen.insert(**u))
            .map(|u| TypedValue::Uuid(*u))
            .collect();
        let row_store = self.storage.row_store();
        let mut chunks = Vec::new();
        for part in persistence_kit::in_list_chunks(&values) {
            let predicate = StoragePredicate::In(Column::new("chunks", "id"), part.to_vec());
            let rows = row_store
                .query_as_of("chunks", Some(&predicate), &[], None, None, as_of)
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
            chunks.extend(rows.iter().filter_map(decode_chunk));
        }
        Ok(chunks)
    }

    pub fn chunks_for_source(&self, source_id: &str, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Vec<Chunk>> {
        let predicate = StoragePredicate::Eq(
            Column::new("chunks", "source_id"),
            TypedValue::Text(source_id.to_string()),
        );
        let order = vec![OrderClause::new(
            Column::new("chunks", "start_offset"),
            OrderDirection::Ascending,
        )];
        let rows = self
            .storage
            .row_store()
            .query_as_of("chunks", Some(&predicate), &order, None, None, as_of)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(rows.iter().filter_map(decode_chunk).collect())
    }
}
