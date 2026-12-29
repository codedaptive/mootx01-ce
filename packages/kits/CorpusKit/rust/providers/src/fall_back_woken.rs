//! What a lookup waiting on a fall-back (`FallBackWatch`) is woken with.

/// What ends a lookup's wait for a fall-back.
pub enum Woken {
    /// The fall-back ended, whatever its result.
    Moved,
}
