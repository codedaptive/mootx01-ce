//! `VectorKind`: the wire-level tag of the `kind` column.

/// Wire-level tag stored in the `kind` INTEGER column of `vectors`.
///
/// Values are stable — never renumber or remove a variant.
#[repr(i64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VectorKind {
    /// 32-byte Engram wire form. 4 × u64 LE.
    Binary = 0,
    /// `dim` × f32 LE.
    Float32 = 1,
    /// `dim` × i8 plus a per-vector `scale` (symmetric quantisation per
    /// the ratified policy, SYNAPSEKIT_SPEC §I-4a). Written as encoder span
    /// rows by `VectorStore::write_span_vectors` (layout SYNAPSEKIT_SPEC
    /// §I-4b); `decode_payload` treats an Int8 row without a scale as
    /// malformed.
    Int8 = 2,
    /// Container centroid/topic coefficients; kept out of source float indexes.
    Container = 3,
}

impl VectorKind {
    /// Decode from the raw integer stored in the `kind` column.
    /// Returns `None` for unrecognised values (forward compatibility).
    pub fn from_raw(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::Binary),
            1 => Some(Self::Float32),
            2 => Some(Self::Int8),
            3 => Some(Self::Container),
            _ => None,
        }
    }

    /// The stable raw integer for the `kind` column.
    pub fn raw(self) -> i64 {
        self as i64
    }
}
