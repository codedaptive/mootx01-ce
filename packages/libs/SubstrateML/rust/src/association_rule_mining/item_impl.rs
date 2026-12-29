//! Inherent impl of `Item`.

use super::Item;

impl Item {
    pub fn new(field: u8, value: u8) -> Self {
        Self { field, value }
    }

    /// Packed u16 ordering key.
    /// Layout (high → low): field:8 | value:8.
    #[inline]
    pub fn packed(&self) -> u16 {
        ((self.field as u16) << 8) | (self.value as u16)
    }
}
