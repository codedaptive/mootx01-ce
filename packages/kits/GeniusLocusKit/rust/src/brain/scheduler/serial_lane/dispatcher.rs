// `Dispatcher`: the routing surface the serial lane calls to execute
// `propose` and `associate` emissions.

use crate::brain::scheduler::api::*;

/// Routing surface the scheduler calls back into to execute `propose`
/// and `associate` emissions against the live coordinator.
///
/// `now_nanos` is threaded from the drain loop so verb calls satisfy
/// the Rust determinism convention (explicit `now` everywhere, never
/// `SystemTime::now()` inside the coordinator).
///
/// Return contract for `dispatch_propose` and `dispatch_associate`:
///   `Ok(true)`  — verb succeeded → records `Routed`
///   `Ok(false)` — verb raised `VerbError::NotSupportedByEstate` →
///                 records `RoutedButVerbStubbed`
///   `Err(msg)`  — any other verb or dispatch failure → records `RouteFailed`
pub trait Dispatcher: Send + Sync {
    fn dispatch_propose(
        &self,
        handle: &EstateHandleID,
        frame: &ProposalFrame,
        now_nanos: i64,
    ) -> Result<bool, String>;

    fn dispatch_associate(
        &self,
        handle: &EstateHandleID,
        frame: &AssociationFrame,
        now_nanos: i64,
    ) -> Result<bool, String>;
}
