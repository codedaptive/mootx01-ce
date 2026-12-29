//! `FloatScanTopK`: the bounded top-k of the float table scan.

/// One retained candidate.
struct ScanEntry {
    distance: f32,
    vec_hash: u64,
    item_id: String,
    vector_index: u32,
}

/// Bounded top-`k` list for the float table scan, kept ordered best-first.
///
/// `offer` takes the candidate by reference and copies it only when it earns
/// a place, reusing the buffer of the entry it displaces, so a scan that
/// keeps `k` results makes no allocation per candidate: not for the vector,
/// not for the key, not for a rejected row. The payload hash that breaks
/// distance ties is computed only when a candidate is not strictly worse
/// than the current worst, which is a small fraction of a long scan.
pub struct FloatScanTopK {
    k: usize,
    nearest: bool,
    /// Best first (index 0), worst last. At most `k` entries.
    entries: Vec<ScanEntry>,
}

impl FloatScanTopK {
    /// A list keeping the `k` smallest distances (`nearest`) or the `k`
    /// largest. Capacity for 64 entries is reserved up front; a larger `k`
    /// grows the list as it fills.
    pub fn new(k: usize, nearest: bool) -> Self {
        FloatScanTopK { k, nearest, entries: Vec::with_capacity(k.min(64)) }
    }

    /// True when `candidate` ranks strictly before `other`: better distance
    /// (smaller for nearest, larger for farthest), then smaller `vec_hash`,
    /// then smaller `item_id`, then smaller `vector_index`.
    fn ranks_before(
        &self,
        distance: f32,
        vec_hash: u64,
        item_id: &str,
        vector_index: u32,
        other: &ScanEntry,
    ) -> bool {
        if distance != other.distance {
            return if self.nearest { distance < other.distance } else { distance > other.distance };
        }
        if vec_hash != other.vec_hash {
            return vec_hash < other.vec_hash;
        }
        if item_id != other.item_id {
            return item_id < other.item_id.as_str();
        }
        vector_index < other.vector_index
    }

    /// Offer one candidate: its `distance`, the raw `payload_bytes` it was
    /// scored from (hashed for the tie-break), and its key parts.
    pub fn offer(&mut self, distance: f32, payload_bytes: &[u8], item_id: &str, vector_index: u32) {
        if self.k == 0 {
            return;
        }
        let full = self.entries.len() >= self.k;
        if full {
            // A strictly worse distance loses without looking at the payload.
            // NaN compares unequal to everything and ranks before nothing,
            // so it is rejected here once the list is full.
            let worst = self.entries[self.entries.len() - 1].distance;
            if distance != worst {
                let better = if self.nearest { distance < worst } else { distance > worst };
                if !better {
                    return;
                }
            }
        }
        let vec_hash = crate::engine::fnv1a64(payload_bytes);
        if full {
            let worst = &self.entries[self.entries.len() - 1];
            if !self.ranks_before(distance, vec_hash, item_id, vector_index, worst) {
                return;
            }
        }
        // The displaced worst entry donates its id buffer to the newcomer.
        let mut id = match if full { self.entries.pop() } else { None } {
            Some(displaced) => displaced.item_id,
            None => String::with_capacity(item_id.len()),
        };
        id.clear();
        id.push_str(item_id);
        let mut at = self.entries.len();
        while at > 0
            && self.ranks_before(distance, vec_hash, &id, vector_index, &self.entries[at - 1])
        {
            at -= 1;
        }
        self.entries.insert(at, ScanEntry { distance, vec_hash, item_id: id, vector_index });
    }

    /// The retained candidates as `(distance, item_id)`, best first.
    pub fn into_matches(self) -> Vec<(f32, String)> {
        self.entries.into_iter().map(|e| (e.distance, e.item_id)).collect()
    }

    /// Number of candidates currently retained.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when nothing has been retained.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
