// Over 150 lines: MatrixT's single inherent impl block, kept whole.

use crate::matrix_wire_error::MatrixWireError;

use super::{CausalityKey, MatrixT};

impl MatrixT {
    /// Lower edge in minutes of each lag bucket. Bucket k covers
    /// `[edges[k], edges[k + 1])`; bucket 7 runs up to `MAX_LAG_MINUTES`.
    pub const BUCKET_EDGES_MINUTES: [i32; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
    /// Exclusive upper bound on lag in minutes. Lags at or above it are out of range.
    pub const MAX_LAG_MINUTES: i32 = 256;

    /// Bucket index for a time difference in minutes, or None if
    /// out of range (< 1 or >= 256).
    pub fn lag_bucket(minutes: i32) -> Option<u8> {
        if !(1..Self::MAX_LAG_MINUTES).contains(&minutes) {
            return None;
        }
        let mut b: u8 = 0;
        for k in 0..Self::BUCKET_EDGES_MINUTES.len() {
            if Self::BUCKET_EDGES_MINUTES[k] <= minutes {
                b = k as u8;
            } else {
                break;
            }
        }
        Some(b)
    }

    /// Empty matrix.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Sorted stored cells as `(key, count)` pairs.
    pub fn entries(&self) -> &[(CausalityKey, i64)] {
        &self.entries
    }

    /// Number of stored cells.
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Count for one key, zero if absent.
    pub fn count(&self, key: CausalityKey) -> i64 {
        match self
            .entries
            .binary_search_by_key(&key.packed(), |e| e.0.packed())
        {
            Ok(idx) => self.entries[idx].1,
            Err(_) => 0,
        }
    }

    /// Sum of all cell counts (wrapping).
    pub fn total_count(&self) -> i64 {
        let mut sum: i64 = 0;
        for (_, c) in &self.entries {
            sum = sum.wrapping_add(*c);
        }
        sum
    }

    /// Add `delta` to one cell. Inserts when absent (a negative delta is stored
    /// as-is), and removes the cell when the result is zero. A zero delta is a no-op.
    pub fn increment(&mut self, key: CausalityKey, delta: i64) {
        if delta == 0 {
            return;
        }
        match self
            .entries
            .binary_search_by_key(&key.packed(), |e| e.0.packed())
        {
            Ok(idx) => {
                let new_count = self.entries[idx].1.wrapping_add(delta);
                if new_count == 0 {
                    self.entries.remove(idx);
                } else {
                    self.entries[idx].1 = new_count;
                }
            }
            Err(idx) => {
                self.entries.insert(idx, (key, delta));
            }
        }
    }

    /// Apply an ordered pair (row_a precedes row_b by lag_minutes).
    /// If lag_minutes is out of range, no update is performed.
    pub fn apply_pair(
        &mut self,
        delta: i64,
        row_a_field_values: &[(u8, u8)],
        row_b_field_values: &[(u8, u8)],
        lag_minutes: i32,
    ) {
        if delta == 0 {
            return;
        }
        let bucket = match Self::lag_bucket(lag_minutes) {
            Some(b) => b,
            None => return,
        };
        for &a in row_a_field_values {
            for &b in row_b_field_values {
                let key = CausalityKey::new(a.0, a.1, b.0, b.1, bucket);
                self.increment(key, delta);
            }
        }
    }

    /// Clear all cells.
    pub fn reset(&mut self) {
        self.entries.clear();
    }

    // Canonical wire form: u32 LE count, then per entry:
    //   packed key u64 LE, count i64 LE.

    /// Append the canonical wire form to `out`.
    pub fn write_wire(&self, out: &mut Vec<u8>) {
        let n = self.entries.len() as u32;
        out.extend_from_slice(&n.to_le_bytes());
        for (key, count) in &self.entries {
            out.extend_from_slice(&key.packed().to_le_bytes());
            out.extend_from_slice(&count.to_le_bytes());
        }
    }

    /// Parse the canonical wire form, validating its length and key ranges.
    /// Decoded keys must be strictly ascending; duplicates and descending keys
    /// return distinct `MatrixWireError` variants. Zero counts and reserved bits
    /// 0–23 are accepted; reserved bits do not participate in key comparisons.
    pub fn read_wire(bytes: &[u8]) -> Result<Self, MatrixWireError> {
        if bytes.len() < 4 {
            return Err(MatrixWireError::LengthMismatch);
        }
        let mut nbuf = [0u8; 4];
        nbuf.copy_from_slice(&bytes[0..4]);
        let n = usize::try_from(u32::from_le_bytes(nbuf))
            .map_err(|_| MatrixWireError::LengthMismatch)?;
        // Validate the declared size before reserving storage or indexing entries.
        let expected = n.checked_mul(16).and_then(|size| size.checked_add(4))
            .ok_or(MatrixWireError::LengthMismatch)?;
        if bytes.len() != expected {
            return Err(MatrixWireError::LengthMismatch);
        }
        let mut entries: Vec<(CausalityKey, i64)> = Vec::with_capacity(n);
        let mut off = 4;
        for _ in 0..n {
            let mut kbuf = [0u8; 8];
            kbuf.copy_from_slice(&bytes[off..off + 8]);
            off += 8;
            let packed = u64::from_le_bytes(kbuf);
            let mut cbuf = [0u8; 8];
            cbuf.copy_from_slice(&bytes[off..off + 8]);
            off += 8;
            let count = i64::from_le_bytes(cbuf);
            let key = CausalityKey {
                source_field: ((packed >> 56) & 0xFF) as u8,
                source_value: ((packed >> 48) & 0xFF) as u8,
                target_field: ((packed >> 40) & 0xFF) as u8,
                target_value: ((packed >> 32) & 0xFF) as u8,
                lag_bucket: ((packed >> 24) & 0xFF) as u8,
            };
            if key.source_field >= 64 || key.source_value >= 64 || key.target_field >= 64
                || key.target_value >= 64 || key.lag_bucket >= 8 {
                return Err(MatrixWireError::FieldOutOfRange);
            }
            // Compare decoded keys, not wire words: decoding drops reserved bits.
            if let Some((previous, _)) = entries.last() {
                if key == *previous { return Err(MatrixWireError::DuplicateKey); }
                if key.packed() < previous.packed() { return Err(MatrixWireError::UnsortedKeys); }
            }
            entries.push((key, count));
        }
        Ok(Self { entries })
    }
}
