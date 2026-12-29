use super::AssociationDecayClass;
use std::cmp::Ordering;

impl Ord for AssociationDecayClass {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw_value().cmp(&other.raw_value())
    }
}
