//! `EstateCoordinator::accept_transferred_derivation`: one transferred result's acceptance.

use crate::{EstateCoordinator, EstateHandle};
use crate::derivations::DerivationDisposition;
use super::DerivationReceiverPolicies;

impl EstateCoordinator {
    /// Accepts one transferred result under `policies`, restoring the best
    /// survivor first when its work key's pointer dangles. `now_millis` is this
    /// device's time; it stamps the audit event of a fact refresh the
    /// acceptance applies.
    ///
    /// # Errors
    /// In this order: `EstateQuiesced`'s text for a quiesced or draining
    /// estate; `estate not open` for a stale handle; then the text of a
    /// storage or acceptance failure.
    pub fn accept_transferred_derivation(&self, handle: &EstateHandle, result_id: &str,
        policies: &DerivationReceiverPolicies, now_millis: i64) -> Result<DerivationDisposition,String> {
        self.accept_received(handle,result_id,policies,now_millis,true).map_err(String::from)
    }
}
