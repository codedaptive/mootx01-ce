// corpus_merkle_roots.rs: the per-corpus and estate Merkle root recompute and reads.

use super::{corpus_merkle_root_value, corpus_uuid, BundleStore};
use std::collections::BTreeMap;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use substrate_lib::merkle_hash;
use substrate_types::content_hash::ContentHash;
use substrate_types::merkle_root::MerkleRoot;

impl BundleStore {
    // ── Per-corpus Merkle root ──

    /// Open repairs missing or stale rollups for chunks applied without one.
    /// A stored NULL is current for a fully scrubbed source, but a missing
    /// metadata row still needs to be created, even for a NULL root.
    pub(crate) fn recompute_all_corpus_merkle_roots(&self) -> CorpusKitResult<()> {
        let rows = self.storage.row_store();
        let mut stored = BTreeMap::new();
        for row in rows.query_projected(
            "corpus_metadata", &["source_id", "merkle_root"], None, &[], None, None,
        ).map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))? {
            if let Some(TypedValue::Text(source)) = row.get("source_id") {
                stored.insert(source.clone(), row.get("merkle_root").cloned().unwrap_or(TypedValue::Null));
            }
        }
        for source_id in self.all_source_ids(None)? {
            let root = corpus_merkle_root_value(&source_id, rows.as_ref())?;
            if stored.get(&source_id) == Some(&root) {
                continue;
            }
            let values = BTreeMap::from([
                ("source_id".into(), TypedValue::Text(source_id)),
                ("merkle_root".into(), root),
            ]);
            rows.upsert("corpus_metadata", values, &["source_id".into()])
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        }
        Ok(())
    }

    /// Returns the current per-corpus Merkle root for the given source.
    /// Returns `MerkleRoot::EMPTY` if the corpus has no metadata row yet.
    pub fn corpus_merkle_root(&self, source_id: &str) -> CorpusKitResult<MerkleRoot> {
        let predicate = StoragePredicate::Eq(
            Column::new("corpus_metadata", "source_id"),
            TypedValue::Text(source_id.to_string()),
        );
        let rows = self
            .storage
            .row_store()
            .query("corpus_metadata", Some(&predicate), &[], Some(1), None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        match rows.first() {
            Some(row) => match row.get("merkle_root") {
                Some(TypedValue::Blob(data)) if data.len() == 32 => {
                    let mut bytes = [0u8; 32];
                    bytes.copy_from_slice(data);
                    Ok(MerkleRoot::new(bytes))
                }
                _ => Ok(MerkleRoot::EMPTY),
            },
            None => Ok(MerkleRoot::EMPTY),
        }
    }

    /// Returns the estate-level corpus Merkle root — the interior hash
    /// over all per-corpus roots. Returns `MerkleRoot::EMPTY` when no
    /// corpora exist.
    pub fn global_corpus_merkle_root(&self) -> CorpusKitResult<MerkleRoot> {
        let rows = self
            .storage
            .row_store()
            .query("corpus_metadata", None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut child_hashes: Vec<([u8; 16], ContentHash)> = Vec::new();
        for row in &rows {
            let source_id = match row.get("source_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            let c_uuid = corpus_uuid(&source_id);
            let root_bytes = match row.get("merkle_root") {
                Some(TypedValue::Blob(data)) if data.len() == 32 => {
                    let mut bytes = [0u8; 32];
                    bytes.copy_from_slice(data);
                    bytes
                }
                _ => *MerkleRoot::EMPTY.bytes(),
            };
            child_hashes.push((*c_uuid.as_bytes(), ContentHash::new(root_bytes)));
        }
        Ok(merkle_hash::interior(&child_hashes))
    }
}
