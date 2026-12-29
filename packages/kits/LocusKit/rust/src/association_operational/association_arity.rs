/// The arity of an association. Per cookbook §2.4 bits 18–19. Contiguous
/// encoding. Nothing in LocusKit writes these bits, so every association is
/// `Binary`; `NAry` (raw 1) is defined, and no LocusKit path writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum AssociationArity {
    Binary = 0,
    NAry = 1,
}
