use super::*;

impl KGFact {
    /// Decode bit 15 of `operational_bitmap` (contract 2.0.0 C17). True for
    /// a machine-extracted fact the user has not yet accepted or declined:
    /// every fact the extraction duty stores is provisional. A manually
    /// filed fact is not, and neither is any fact stored before the bit
    /// existed (they predate review), which is why provisional is the set
    /// bit and accepted the clear one. Accept clears the bit
    /// (`DrawerStore::accept_kg_fact`); decline retires the fact.
    pub fn is_provisional(&self) -> bool {
        self.operational_bitmap & Self::PROVISIONAL_MASK != 0
    }
}
