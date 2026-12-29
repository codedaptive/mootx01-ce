// brain/conflict_projection_pass/conflict_coordinate_index.rs — the in-memory
// coordinate index that buckets signatures by (key, dimension).

use std::collections::HashMap;
use substrate_ml::conflict_projection::ConflictSignature;

use super::DEFAULT_BUCKET_CAP;

/// In-memory coordinate index: signatures bucketed by (key, dimension).
/// Evaluation is pairwise WITHIN a bucket only — two claims on different
/// coordinates are Irrelevant by construction and never meet. Bucket
/// membership is insertion-ordered and the pair walk is deterministic.
#[derive(Debug, Clone)]
pub struct ConflictCoordinateIndex {
    pub bucket_cap: usize,
    /// Buckets keyed by `<key>|<dimension>`, insertion-ordered values.
    buckets: HashMap<String, Vec<ConflictSignature>>,
    /// Bucket keys that hit the cap, in first-truncation order.
    truncated_bucket_keys: Vec<String>,
}

impl Default for ConflictCoordinateIndex {
    fn default() -> Self {
        Self::new(DEFAULT_BUCKET_CAP)
    }
}

impl ConflictCoordinateIndex {
    pub fn new(bucket_cap: usize) -> Self {
        Self { bucket_cap, buckets: HashMap::new(), truncated_bucket_keys: Vec::new() }
    }

    /// Number of buckets currently truncated (report line: only when > 0).
    pub fn truncated_buckets(&self) -> usize {
        self.truncated_bucket_keys.len()
    }

    /// Bucket keys that hit the cap, in first-truncation order.
    pub fn truncated_bucket_keys(&self) -> &[String] {
        &self.truncated_bucket_keys
    }

    /// Coordinate bucket key for a signature.
    pub fn bucket_key(signature: &ConflictSignature) -> String {
        format!("{}|{}", signature.key, signature.dimension)
    }

    /// Insert one signature; drops it (and marks the bucket truncated)
    /// when the bucket is full.
    pub fn insert(&mut self, signature: ConflictSignature) {
        let key = Self::bucket_key(&signature);
        let bucket = self.buckets.entry(key.clone()).or_default();
        if bucket.len() >= self.bucket_cap {
            if !self.truncated_bucket_keys.contains(&key) {
                self.truncated_bucket_keys.push(key);
            }
            return;
        }
        bucket.push(signature);
    }

    /// Insert many, in order.
    pub fn insert_all(&mut self, signatures: impl IntoIterator<Item = ConflictSignature>) {
        for signature in signatures {
            self.insert(signature);
        }
    }

    /// All within-bucket unordered pairs, deterministically ordered:
    /// buckets by sorted bucket key, pairs by (i, j) insertion index.
    /// Self-pairs from the same source drawer are skipped — one drawer
    /// restating its own claim is not a conflict candidate.
    pub fn pairs(&self) -> Vec<(ConflictSignature, ConflictSignature)> {
        let mut result = Vec::new();
        let mut keys: Vec<&String> = self.buckets.keys().collect();
        keys.sort();
        for key in keys {
            let bucket = &self.buckets[key];
            if bucket.len() < 2 {
                continue;
            }
            for i in 0..bucket.len() - 1 {
                for j in (i + 1)..bucket.len() {
                    if bucket[i].source_drawer_id == bucket[j].source_drawer_id {
                        continue;
                    }
                    result.push((bucket[i].clone(), bucket[j].clone()));
                }
            }
        }
        result
    }
}
