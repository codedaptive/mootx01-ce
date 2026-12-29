use super::CooccurrenceKey;

impl CooccurrenceKey {
    /// Build a key. Panics unless each field index and value fits in 6 bits.
    pub fn new(field_i: u8, value_i: u8, field_j: u8, value_j: u8) -> Self {
        assert!(field_i < 64 && field_j < 64, "field index must fit in 6 bits");
        assert!(value_i < 64 && value_j < 64, "field value must fit in 6 bits (I-15)");
        Self {
            field_i,
            value_i,
            field_j,
            value_j,
        }
    }

    /// Packed u32 ordering. The layout is part of the wire format.
    /// Layout (high → low): field_i:8 | value_i:8 | field_j:8 | value_j:8.
    #[inline]
    pub fn packed(&self) -> u32 {
        ((self.field_i as u32) << 24)
            | ((self.value_i as u32) << 16)
            | ((self.field_j as u32) << 8)
            | (self.value_j as u32)
    }
}
