//! `ResidentFloatIndices`: `Drop`, which credits every charge back. A child
//! module so it reads the private `ledger` and `owner` fields.

use super::ResidentFloatIndices;

impl Drop for ResidentFloatIndices {
    /// A dropped store leaves nothing charged against the shared cap.
    fn drop(&mut self) {
        self.ledger.release_all(&self.owner);
    }
}
