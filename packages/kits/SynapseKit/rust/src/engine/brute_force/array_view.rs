//! `ArrayView`: read access to the array an index serves.

use super::*;

/// Read access to the array an index currently serves: its own, or the read
/// guard of the followed store cell. Derefs to `ResidentVectorArray`, so a
/// caller reads it the same either way.
pub enum ArrayView<'a> {
    /// The index's own array.
    Own(&'a ResidentVectorArray),
    /// The followed cell's array, read-locked for the guard's lifetime.
    Shared(RwLockReadGuard<'a, ResidentVectorArray>),
}

impl Deref for ArrayView<'_> {
    type Target = ResidentVectorArray;
    fn deref(&self) -> &ResidentVectorArray {
        match self {
            ArrayView::Own(a) => a,
            ArrayView::Shared(g) => g,
        }
    }
}
