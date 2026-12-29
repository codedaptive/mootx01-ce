use crate::audit_gate::{basis, FieldSlot};
use super::Vocabulary;

impl Vocabulary {
    pub fn slot_for(&self, target: &FieldSlot) -> Option<FieldSlot> {
        if let Some(b) = basis().into_iter().find(|b| b.addr_eq(target)) { return Some(b); }
        self.union.iter().find(|u| u.addr_eq(target)).cloned()
    }
}
