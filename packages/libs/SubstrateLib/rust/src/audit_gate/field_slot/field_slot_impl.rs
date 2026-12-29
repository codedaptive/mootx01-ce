use std::collections::HashSet;
use crate::audit_gate::Column;
use super::FieldSlot;

impl FieldSlot {
    pub fn new(column: Column, shift: u32, width: u32, label: &str) -> Self {
        Self { column, shift, width, label: label.to_string(), legal_values: HashSet::new() }
    }
    pub fn with_values(column: Column, shift: u32, width: u32, label: &str, values: &[i64]) -> Self {
        Self { column, shift, width, label: label.to_string(),
               legal_values: values.iter().copied().collect() }
    }
    /// [0, 2^width). width>=63 ⇒ i64::MAX.
    pub fn capacity(&self) -> i64 { if self.width >= 63 { i64::MAX } else { 1i64 << self.width } }
    pub fn bit_mask(&self) -> u64 {
        if self.width == 0 { 0 }
        else if self.width >= 64 { u64::MAX }
        else { ((1u64 << self.width) - 1) << self.shift }
    }
    pub fn admits_value(&self, value: i64) -> bool {
        if value < 0 || value >= self.capacity() { return false; }
        if self.legal_values.is_empty() { return true; }
        self.legal_values.contains(&value)
    }
    /// Slot identity is column + shift + width.
    pub(in crate::audit_gate) fn addr_eq(&self, o: &FieldSlot) -> bool {
        self.column == o.column && self.shift == o.shift && self.width == o.width
    }
}
