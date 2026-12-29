// pairing/pairing_record_impl.rs
//
// Inherent impl of `PairingRecord`.

use super::PairingRecord;

impl PairingRecord {
    pub fn is_active(&self) -> bool {
        self.dissolved_at.is_none()
    }
}
