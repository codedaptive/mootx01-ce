//! `FloatBruteForceIndex::search_directed`: the scan-and-rank both directions share.

use super::*;

impl FloatBruteForceIndex {
    /// Shared scan-and-rank for both directions. `search` (the trait method)
    /// calls this with `Nearest`; `search_farthest` calls it with `Farthest`.
    /// The validation, scan, and cosine arithmetic are identical for both —
    /// only the ordering differs.
    pub(super) fn search_directed(
        &self,
        probe: &VectorPayload,
        metric: DenseMetric,
        k: usize,
        filter: Option<&MetadataFilter>,
        direction: SearchDirection,
    ) -> Result<Vec<DenseHit>, SynapseKitError> {
        if probe.kind != VectorKind::Float32 {
            return Err(SynapseKitError::InvalidPayload(format!(
                "FloatBruteForceIndex.search: probe.kind={:?}; expected Float32",
                probe.kind
            )));
        }
        let float_metric = match metric {
            DenseMetric::Float(fm) => fm,
            _ => {
                return Err(SynapseKitError::InvalidPayload(format!(
                    "FloatBruteForceIndex.search: metric={:?} is not a float metric; use the binary lane for binary metrics",
                    metric
                )));
            }
        };

        let arr = match &self.array {
            None => return Ok(vec![]),
            Some(a) => a,
        };
        if arr.kind != VectorKind::Float32 {
            return Err(SynapseKitError::InvalidPayload(format!(
                "FloatBruteForceIndex.search: resident array kind={:?}; expected Float32",
                arr.kind
            )));
        }
        if arr.stride == 0 {
            return Ok(vec![]);
        }
        let dim = arr.stride / 4;
        if probe.bytes.len() != arr.stride {
            return Err(SynapseKitError::InvalidPayload(format!(
                "FloatBruteForceIndex.search: probe byte count {} does not match array stride {}",
                probe.bytes.len(),
                arr.stride
            )));
        }

        // Bounds the whole scan ONCE, so the per-slot accessor below cannot
        // slice past the end of `storage`.
        //
        // `vector_bytes` indexes `storage[start..start + stride]` with no
        // bounds check, and the loop's own guards cover tombstones and the
        // KEYS vector — not the storage buffer. When an array's header
        // (`count`, `stride`) claims more bytes than `storage` holds, every
        // slot past the real end slices out of range and Rust panics, taking
        // the daemon with it.
        //
        // One comparison per scan rather than one per row.
        let required_bytes = arr.count.saturating_mul(arr.stride);
        if required_bytes > arr.storage.len() {
            return Err(SynapseKitError::InvalidPayload(format!(
                "resident float array header claims {} slots x {} bytes = {}, \
                 but storage holds {} bytes — refusing to scan out of range",
                arr.count,
                arr.stride,
                required_bytes,
                arr.storage.len()
            )));
        }

        let probe_floats = decode_f32_le(&probe.bytes);

        // Collect scored candidates (shared scan — same cosine for both directions).
        // vec_hash is FNV-1a over the raw slot bytes: same content → same embedding
        // → same bytes → same hash, giving a content-derived tiebreak stable across
        // estate imports (UUIDs are not stable across imports).
        let mut scored: Vec<(f32, &VectorRecordKey, u64)> = Vec::with_capacity(arr.count);
        for i in 0..arr.count {
            if arr.is_tombstoned(i) {
                continue;
            }
            if i >= arr.keys.len() {
                continue;
            }
            let key = &arr.keys[i];
            if let Some(f) = filter {
                if !f.accepts(key) {
                    continue;
                }
            }
            let slot_bytes = arr.vector_bytes(i);
            let slot_floats = decode_f32_le(slot_bytes);
            let candidate: Vec<f32> = if slot_floats.len() == dim {
                slot_floats
            } else {
                let mut v = slot_floats;
                v.resize(dim, 0.0);
                v
            };
            let dist = float_distance(&probe_floats, &candidate, float_metric);
            let hash = super::super::fnv1a64(slot_bytes);
            scored.push((dist, key, hash));
        }

        // Sort by direction; tie-break: vec_hash ascending (content-derived),
        // then key ascending as final backstop for identical vectors.
        //   Nearest  → distance ascending  (smallest cosine distance first).
        //   Farthest → distance descending (largest cosine distance first =
        //              most dissimilar first, anti-similarity).
        scored.sort_by(|a, b| {
            let primary = match direction {
                SearchDirection::Nearest => a.0.partial_cmp(&b.0),
                SearchDirection::Farthest => b.0.partial_cmp(&a.0),
            }
            .unwrap_or(std::cmp::Ordering::Equal);
            primary.then(a.2.cmp(&b.2)).then(a.1.cmp(b.1))
        });

        let results: Vec<DenseHit> = scored
            .iter()
            .take(k)
            .map(|(dist, key, _hash)| DenseHit {
                key: (*key).clone(),
                // Lossless and order-preserving, so `raw_distance` keeps
                // negative and near-tied distances in the order sorted above.
                raw_distance: DenseHit::encode_float_distance(*dist),
                metric,
            })
            .collect();

        Ok(results)
    }
}

/// Decode a byte slice as `dim` IEEE-754 little-endian f32 values.
fn decode_f32_le(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}
