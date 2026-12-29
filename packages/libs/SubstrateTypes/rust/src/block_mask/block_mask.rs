/// Typed block-selection bitmask for Fingerprint256 Hamming
/// distance. Bit n set ⇒ include block n in the computation.
///
/// Transparent newtype over u8. `BLOCK0`..`BLOCK3` each select one
/// block; `ALL` and `NONE` select all four or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct BlockMask(pub u8);
