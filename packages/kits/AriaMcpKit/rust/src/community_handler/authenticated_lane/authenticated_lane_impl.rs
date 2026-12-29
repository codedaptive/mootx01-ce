//! `impl AuthenticatedLane`: the manager session and its accessors.

use uuid::Uuid;

use super::super::{FirstPartyRecallPolicy, ManagerLaneCapability};
use super::AuthenticatedLane;

impl AuthenticatedLane {
    /// A new manager session, at `NO_GRANT`. It takes a borrowed
    /// `ManagerLaneCapability`, so no public call mints one without the
    /// capability the serve hands its host, and one capability opens many
    /// sessions. Its policy is fixed, so nothing can widen it, and the
    /// dispatcher never reads the live grant for it (R-363).
    ///
    /// Each call mints a new random session. Keep one lane for one manager
    /// session and pass it to every call of that session: a provider cursor
    /// from `moot_memory_list` follows only on the lane that issued it, and a
    /// lane built by another call is a new session.
    pub fn manager_session(_capability: &ManagerLaneCapability) -> Self {
        AuthenticatedLane { recall_policy: FirstPartyRecallPolicy::NO_GRANT, session_id: Uuid::new_v4() }
    }

    pub fn recall_policy(&self) -> FirstPartyRecallPolicy {
        self.recall_policy
    }

    /// The private key of this lane's provider session.
    pub(crate) fn session_id(&self) -> Uuid {
        self.session_id
    }
}
