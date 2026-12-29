// `CoordinatorDispatcher`: the production dispatcher that routes scheduler
// emissions through the live `EstateCoordinator` verb surface.

use std::sync::{Arc, Mutex};

use super::Dispatcher;
use crate::brain::scheduler::api::*;
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;
use crate::verbs::frames::{
    AssociateFrame as VerbAssociateFrame, ProposeFrame as VerbProposeFrame,
};
use crate::verbs::lexicon::VerbError;

/// Production dispatcher that routes scheduler emissions through the
/// live `EstateCoordinator` verb surface.
///
/// The coordinator is shared behind a `Mutex` so the same `EstateCoordinator`
/// that the application uses for direct verb calls can also service
/// scheduler-driven emissions — single ownership, no duplication of estate state.
///
/// The stored `handle` is the live `EstateHandle` for this estate. The
/// scheduler's `EstateHandleID` string is checked against the handle's UUID for
/// belt-and-suspenders safety; a mismatch records `RouteFailed` because it
/// indicates the scheduler was wired to the wrong coordinator instance.
///
/// `VerbError::NotSupportedByEstate` is mapped to `Ok(false)` (recorded as
/// `RoutedButVerbStubbed`). All other failures propagate as `Err(reason)`
/// (recorded as `RouteFailed`).
pub struct CoordinatorDispatcher {
    /// Shared coordinator that owns the live estate. `Mutex` because the estate
    /// coordinator's verb methods take `&self` (interior mutation via the
    /// underlying SQLite connection), which is already thread-safe; the `Mutex`
    /// exists to satisfy `Send + Sync` for the `Dispatcher` trait bound.
    pub coordinator: Arc<Mutex<EstateCoordinator>>,
    /// The specific estate this scheduler services. Stored as a value type so
    /// the dispatcher can validate the incoming `EstateHandleID` without a map
    /// lookup on every emission.
    pub handle: EstateHandle,
}

impl CoordinatorDispatcher {
    /// Construct a dispatcher backed by `coordinator` for `handle`.
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) -> Self {
        Self { coordinator, handle }
    }
}

impl Dispatcher for CoordinatorDispatcher {
    /// Route a `propose` emission from the scheduler to the coordinator's
    /// `propose` verb.
    ///
    /// `now_nanos` is the drain-loop nanosecond timestamp. The coordinator stores
    /// `filed_at` in epoch-milliseconds, so `now_nanos` is converted to
    /// milliseconds by dividing by `1_000_000` before the verb call.
    fn dispatch_propose(
        &self,
        handle_id: &EstateHandleID,
        frame: &ProposalFrame,
        now_nanos: i64,
    ) -> Result<bool, String> {
        // Belt-and-suspenders: verify the incoming handle ID matches the stored
        // handle. A mismatch means the scheduler was constructed with a different
        // handle than the coordinator owns, which is a wiring error in the caller.
        let expected_id = uuid::Uuid::from_bytes(self.handle.estate_uuid).to_string();
        if handle_id != &expected_id {
            return Err(format!(
                "CoordinatorDispatcher handle mismatch: scheduler handle={handle_id}, \
                 coordinator handle={expected_id}"
            ));
        }
        // Convert nanoseconds → epoch-milliseconds for the coordinator's
        // ISO8601-backed `filed_at` column.
        let now_ms = now_nanos / 1_000_000;
        let verb_frame = VerbProposeFrame {
            target: frame.target.clone(),
            kind: frame.kind.clone(),
            justification: frame.justification.clone(),
        };
        let coordinator = self
            .coordinator
            .lock()
            .map_err(|e| format!("coordinator lock poisoned: {e}"))?;
        match coordinator.propose(&self.handle, verb_frame, now_ms) {
            Ok(_) => Ok(true),
            Err(VerbDispatchError::Verb(VerbError::NotSupportedByEstate { .. })) => Ok(false),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Route an `associate` emission from the scheduler to the coordinator's
    /// `associate` verb.
    ///
    /// `now_nanos` is converted to epoch-milliseconds before the call for the
    /// same reason as `dispatch_propose` — the coordinator's `filed_at` column is
    /// epoch-ms.
    fn dispatch_associate(
        &self,
        handle_id: &EstateHandleID,
        frame: &AssociationFrame,
        now_nanos: i64,
    ) -> Result<bool, String> {
        let expected_id = uuid::Uuid::from_bytes(self.handle.estate_uuid).to_string();
        if handle_id != &expected_id {
            return Err(format!(
                "CoordinatorDispatcher handle mismatch: scheduler handle={handle_id}, \
                 coordinator handle={expected_id}"
            ));
        }
        let now_ms = now_nanos / 1_000_000;
        let verb_frame = VerbAssociateFrame {
            a: frame.a.clone(),
            b: frame.b.clone(),
            weight: frame.weight,
        };
        let coordinator = self
            .coordinator
            .lock()
            .map_err(|e| format!("coordinator lock poisoned: {e}"))?;
        match coordinator.associate(&self.handle, verb_frame, now_ms) {
            Ok(_) => Ok(true),
            Err(VerbDispatchError::Verb(VerbError::NotSupportedByEstate { .. })) => Ok(false),
            Err(e) => Err(e.to_string()),
        }
    }
}
