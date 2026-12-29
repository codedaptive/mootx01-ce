use super::{AssociationArity, AssociationDecayClass, AssociationSignalSources};
use crate::association::Association;
use substrate_kernel::bit_field;

impl Association {
    /// Decode bits 0–11 of `operational_bitmap` as the set of signals that
    /// have contributed to this association. A bitset; reserved bits 10–11
    /// and all higher bits are masked off.
    pub fn signal_sources_seen(&self) -> AssociationSignalSources {
        AssociationSignalSources(self.operational_bitmap & AssociationSignalSources::MASK)
    }

    /// Decode bits 12–17 of `operational_bitmap` as an
    /// `AssociationDecayClass`.
    pub fn decay_class(&self) -> AssociationDecayClass {
        AssociationDecayClass::from_raw(bit_field::extract_field(self.operational_bitmap, 12, 6))
    }

    /// Decode bits 18–19 of `operational_bitmap` as an `AssociationArity`.
    pub fn arity(&self) -> AssociationArity {
        AssociationArity::from_raw(bit_field::extract_field(self.operational_bitmap, 18, 2))
    }
}
