/// Canonical 4-byte key for an O-matrix cell. Field indices are
/// 0..63 (6 bits); values are 0..63 (6 bits, the field-width floor
/// I-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CooccurrenceKey {
    /// Field index, 0..63.
    pub field_i: u8,
    /// Field value, 0..63 (I-15).
    pub value_i: u8,
    /// Field index, 0..63.
    pub field_j: u8,
    /// Field value, 0..63 (I-15).
    pub value_j: u8,
}
