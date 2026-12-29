use super::CausalityKey;

impl CausalityKey {
    /// Build a key. Panics unless fields fit in 6 bits and `lag_bucket` is below 8.
    pub fn new(
        source_field: u8,
        source_value: u8,
        target_field: u8,
        target_value: u8,
        lag_bucket: u8,
    ) -> Self {
        assert!(source_field < 64 && target_field < 64,
                "field index must fit in 6 bits");
        assert!(source_value < 64 && target_value < 64,
                "field value must fit in 6 bits (I-15)");
        assert!(lag_bucket < 8, "lag bucket must be 0..7");
        Self {
            source_field,
            source_value,
            target_field,
            target_value,
            lag_bucket,
        }
    }

    /// Packed u64. Layout (high → low):
    ///   source_field:8 | source_value:8 | target_field:8 |
    ///   target_value:8 | lag_bucket:8 | unused:24.
    #[inline]
    pub fn packed(&self) -> u64 {
        ((self.source_field as u64) << 56)
            | ((self.source_value as u64) << 48)
            | ((self.target_field as u64) << 40)
            | ((self.target_value as u64) << 32)
            | ((self.lag_bucket as u64) << 24)
    }
}
