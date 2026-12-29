use super::AssociationDecayClass;
use std::cmp::Ordering;

impl PartialOrd for AssociationDecayClass {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
