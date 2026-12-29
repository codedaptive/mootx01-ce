use std::collections::HashMap;

// MARK: - Writer

/// Append-only little-endian byte writer for basis serialization.
///
/// Every primitive is appended in the fixed little-endian layout documented
/// in the `basis_codec` module doc. The writer holds no provider knowledge —
/// providers compose their blob from these primitives.
#[derive(Default)]
pub struct BasisWriter {
    bytes: Vec<u8>,
}

impl BasisWriter {
    /// Create an empty writer.
    pub fn new() -> Self {
        BasisWriter { bytes: Vec::new() }
    }

    /// Consume the writer and return the accumulated bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// Append a single raw byte (used for the format-version tag).
    pub fn write_byte(&mut self, b: u8) {
        self.bytes.push(b);
    }

    /// Append the 4 ASCII magic bytes that identify a provider's blob.
    pub fn write_magic(&mut self, magic: &[u8; 4]) {
        self.bytes.extend_from_slice(magic);
    }

    /// Append a u32 in little-endian order (low byte first).
    pub fn write_u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Append a u64 in little-endian order (low byte first).
    pub fn write_u64(&mut self, v: u64) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Append an f32 as its IEEE-754 bit pattern, little-endian. Using the
    /// bit pattern guarantees -0.0, NaN, and subnormals round-trip exactly
    /// and match Swift's `Float.bitPattern`.
    pub fn write_f32(&mut self, v: f32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Append a UTF-8 string: u32 LE byte-length prefix, then the bytes.
    pub fn write_string(&mut self, s: &str) {
        let utf8 = s.as_bytes();
        self.write_u32(utf8.len() as u32);
        self.bytes.extend_from_slice(utf8);
    }

    /// Append an f32 vector: u32 LE count, then each f32.
    pub fn write_f32_array(&mut self, a: &[f32]) {
        self.write_u32(a.len() as u32);
        for &x in a {
            self.write_f32(x);
        }
    }

    /// Append an f32 matrix: u32 LE row count, then each row as a
    /// length-prefixed f32 vector (rows may be ragged; each carries its own
    /// length, so jagged matrices round-trip faithfully).
    pub fn write_f32_matrix(&mut self, m: &[Vec<f32>]) {
        self.write_u32(m.len() as u32);
        for row in m {
            self.write_f32_array(row);
        }
    }

    /// Append a `HashMap<String, Vec<f32>>` in lexicographically ascending
    /// key order (UTF-8 byte order). Sorting is REQUIRED for cross-port byte
    /// identity: HashMap iteration order is unspecified, so the keys are
    /// sorted before emission so Rust and Swift agree byte-for-byte. Rust's
    /// `str` ordering is by raw bytes, which is exactly what the Swift port
    /// sorts by.
    pub fn write_string_f32_vector_map(&mut self, map: &HashMap<String, Vec<f32>>) {
        let mut keys: Vec<&String> = map.keys().collect();
        keys.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
        self.write_u32(keys.len() as u32);
        for key in keys {
            self.write_string(key);
            self.write_f32_array(&map[key]);
        }
    }

    /// Append a `HashMap<String, usize>` (term → vocabulary index), sorted
    /// by the key's UTF-8 bytes (same ordering rule as the float-vector map).
    /// Indices are written as u32 LE.
    pub fn write_string_u32_map(&mut self, map: &HashMap<String, usize>) {
        let mut keys: Vec<&String> = map.keys().collect();
        keys.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
        self.write_u32(keys.len() as u32);
        for key in keys {
            self.write_string(key);
            self.write_u32(map[key] as u32);
        }
    }

    /// Append a `HashMap<String, f32>` (term → scalar weight, e.g. an IDF
    /// table), sorted by the key's UTF-8 bytes — the same ordering rule as
    /// the other map writers, so both ports emit identical bytes.
    pub fn write_string_f32_map(&mut self, map: &HashMap<String, f32>) {
        let mut keys: Vec<&String> = map.keys().collect();
        keys.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
        self.write_u32(keys.len() as u32);
        for key in keys {
            self.write_string(key);
            self.write_f32(map[key]);
        }
    }
}
