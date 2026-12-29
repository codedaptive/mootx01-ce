// ingest_postings_shard.rs: `IngestPostingsShard`, a parallel import worker's private postings shard.

use std::collections::HashMap;

use persistence_kit::{EstateConfiguration, SqliteShard, StorageResult, TypedValue};

// MARK: — IngestPostingsShard (bulk import)

/// The iix_* schema of a postings shard: the estate tables' columns and keys,
/// without the item index (a shard is only ever read whole, by the merge).
const SHARD_DDL: &str = "CREATE TABLE IF NOT EXISTS iix_termfreqs (
        term     TEXT NOT NULL,
        item_id  TEXT NOT NULL,
        freq     INTEGER NOT NULL,
        PRIMARY KEY (term, item_id)
    );
    CREATE TABLE IF NOT EXISTS iix_doclens (
        item_id  TEXT NOT NULL PRIMARY KEY,
        length   INTEGER NOT NULL
    );";

/// A parallel import worker's private postings shard: the producer half of
/// the shard-merge pattern. Each worker owns one shard file
/// (`persistence_kit::SqliteShard`, created beside the estate and keyed with
/// the estate configuration's key, the key `Storage::merge_shard` attaches it
/// under, so tokenized user content is protected at rest and the merge can
/// read it), accumulates its slice's postings in memory, and `finish()`
/// writes them in one sorted transaction per table. The estate storage then
/// folds every shard into the durable index via
/// `InvertedIndexStore::merge_shard`.
///
/// Sorted before insert so the shard's (term, item_id) primary-key b-tree is
/// built append-order: the merge's `SELECT ... ORDER BY` is then a straight
/// index scan and the DESTINATION receives key-ordered rows (append-locality).
pub struct IngestPostingsShard {
    shard: SqliteShard,
    rows: Vec<(String, String, i64)>,
    doclens: Vec<(String, i64)>,
}

impl IngestPostingsShard {
    /// Create a fresh shard at `path`, keyed as `configuration` keys its
    /// estate (pass the open estate storage's `configuration()`). The call
    /// FAILS if a file already exists at `path` rather than deleting or
    /// reusing it: shard names carry the estate's db stem, so a collision
    /// means a concurrent import of the SAME estate, a caller bug (the import
    /// drain lease serializes those) that must surface, never be absorbed.
    /// Stale shards from a CRASHED prior import are swept by
    /// `ingest_batch_import_sharded` at entry (safe under the lease), not here.
    pub fn create(path: &str, configuration: &EstateConfiguration) -> StorageResult<Self> {
        let shard = SqliteShard::create(path, configuration)?;
        shard.exec(SHARD_DDL)?;
        Ok(IngestPostingsShard { shard, rows: Vec::new(), doclens: Vec::new() })
    }

    /// Accumulate one document's postings (term→freq) and length in memory.
    pub fn add(&mut self, item_id: &str, tf: &HashMap<String, usize>, doc_len: usize) {
        for (term, freq) in tf {
            self.rows
                .push((term.clone(), item_id.to_string(), *freq as i64));
        }
        self.doclens.push((item_id.to_string(), doc_len as i64));
    }

    /// Sort and write every accumulated row, one transaction per table, then
    /// close the shard. Returns the shard path for the subsequent
    /// `merge_shard`.
    pub fn finish(mut self) -> StorageResult<String> {
        self.rows.sort_unstable();
        self.doclens.sort_unstable();
        let terms: Vec<Vec<TypedValue>> = self
            .rows
            .into_iter()
            .map(|(term, item, freq)| vec![TypedValue::Text(term), TypedValue::Text(item), TypedValue::Int(freq)])
            .collect();
        self.shard.insert("iix_termfreqs", &["term", "item_id", "freq"], &terms)?;
        let lengths: Vec<Vec<TypedValue>> = self
            .doclens
            .into_iter()
            .map(|(item, length)| vec![TypedValue::Text(item), TypedValue::Int(length)])
            .collect();
        self.shard.insert("iix_doclens", &["item_id", "length"], &lengths)?;
        let path = self.shard.path().to_string();
        self.shard.close()?;
        Ok(path)
    }

    /// Best-effort removal of a merged (or abandoned) shard file and its WAL/SHM
    /// sidecars.
    pub fn remove_file(path: &str) {
        SqliteShard::remove_file(path);
    }
}
