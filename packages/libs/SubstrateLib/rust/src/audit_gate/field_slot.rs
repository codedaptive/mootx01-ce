use std::collections::HashSet;
use super::Column;

mod field_slot_impl;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSlot {
    pub column: Column,
    pub shift: u32,
    pub width: u32,
    pub label: String,
    /// Empty ⇒ any value that fits the width. Non-empty ⇒ enumerated.
    pub legal_values: HashSet<i64>,
}
