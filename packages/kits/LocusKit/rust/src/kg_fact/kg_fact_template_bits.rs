use super::*;

impl KGFact {
    /// Highest template bit. Bit 63 is the i64 sign bit and is never assigned.
    pub const MAXIMUM_TEMPLATE_BIT: i64 = 62;

    /// The set template bits, ascending. Bit 63 is ignored: it is never
    /// assigned.
    pub fn template_bits(&self) -> Vec<i64> {
        (0..=Self::MAXIMUM_TEMPLATE_BIT).filter(|bit| self.template_bitmap & (1i64 << bit) != 0).collect()
    }

    /// The mask with each listed bit set, or `None` when any bit is outside
    /// 0–62. Encode side of the `template_bits_v1.json` conformance vector.
    pub fn template_bitmap_for_bits(bits: &[i64]) -> Option<i64> {
        if bits.iter().any(|bit| !(0..=Self::MAXIMUM_TEMPLATE_BIT).contains(bit)) {
            return None;
        }
        Some(bits.iter().fold(0i64, |mask, bit| mask | (1i64 << bit)))
    }
}
