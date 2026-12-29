use crate::matrix_wire_error::MatrixWireError;

use super::{CooccurrenceKey, MatrixO};

impl MatrixO {
    /// Empty matrix.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Sorted stored cells as `(key, count)` pairs.
    pub fn entries(&self) -> &[(CooccurrenceKey, i64)] {
        &self.entries
    }

    /// Number of stored cells.
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Returns the count for a key, zero if not present.
    pub fn count(&self, key: CooccurrenceKey) -> i64 {
        match self
            .entries
            .binary_search_by_key(&key.packed(), |e| e.0.packed())
        {
            Ok(idx) => self.entries[idx].1,
            Err(_) => 0,
        }
    }

    /// Increment one cell by `delta`. Inserts if absent, drops if
    /// zero after increment.
    pub fn increment(&mut self, key: CooccurrenceKey, delta: i64) {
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

    /// Apply a row's (field, value) presence to the matrix.
    /// Iterates all ordered pairs (including i == j) per cookbook
    /// § 6.3.
    pub fn apply_row(&mut self, delta: i64, field_values: &[(u8, u8)]) {
        if delta == 0 {
            return;
        }
        for &a in field_values {
            for &b in field_values {
                let key = CooccurrenceKey::new(a.0, a.1, b.0, b.1);
                self.increment(key, delta);
            }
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

    /// Clear all cells.
    pub fn reset(&mut self) {
        self.entries.clear();
    }

    // Canonical wire form: u32 LE count, then for each entry:
    //   packed key u32 LE, count i64 LE.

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
    /// return distinct `MatrixWireError` variants. Zero counts are accepted.
    pub fn read_wire(bytes: &[u8]) -> Result<Self, MatrixWireError> {
        if bytes.len() < 4 {
            return Err(MatrixWireError::LengthMismatch);
        }
        let mut buf = [0u8; 4];
        buf.copy_from_slice(&bytes[0..4]);
        let n = usize::try_from(u32::from_le_bytes(buf))
            .map_err(|_| MatrixWireError::LengthMismatch)?;
        // Validate the declared size before reserving storage or indexing entries.
        let expected = n.checked_mul(12).and_then(|size| size.checked_add(4))
            .ok_or(MatrixWireError::LengthMismatch)?;
        if bytes.len() != expected {
            return Err(MatrixWireError::LengthMismatch);
        }
        let mut entries: Vec<(CooccurrenceKey, i64)> = Vec::with_capacity(n);
        let mut off = 4;
        for _ in 0..n {
            let mut kbuf = [0u8; 4];
            kbuf.copy_from_slice(&bytes[off..off + 4]);
            off += 4;
            let packed = u32::from_le_bytes(kbuf);
            let mut cbuf = [0u8; 8];
            cbuf.copy_from_slice(&bytes[off..off + 8]);
            off += 8;
            let count = i64::from_le_bytes(cbuf);
            let key = CooccurrenceKey {
                field_i: ((packed >> 24) & 0xFF) as u8,
                value_i: ((packed >> 16) & 0xFF) as u8,
                field_j: ((packed >> 8) & 0xFF) as u8,
                value_j: (packed & 0xFF) as u8,
            };
            if key.field_i >= 64 || key.value_i >= 64 || key.field_j >= 64 || key.value_j >= 64 {
                return Err(MatrixWireError::FieldOutOfRange);
            }
            if let Some((previous, _)) = entries.last() {
                if key == *previous { return Err(MatrixWireError::DuplicateKey); }
                if key.packed() < previous.packed() { return Err(MatrixWireError::UnsortedKeys); }
            }
            entries.push((key, count));
        }
        Ok(Self { entries })
    }
}
