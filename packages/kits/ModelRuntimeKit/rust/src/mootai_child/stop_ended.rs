use std::process::Child;
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;
use super::{ReapPolicy, Shared};

/// The guard of one stop thread's pending stop. When the thread has confirmed
/// the child's exit (`reaped`), dropping it lowers `State.stops_pending`,
/// clears the overdue record of its own child (and no other's), and wakes the
/// starts waiting on them. When the thread ends without that confirmation, which
/// only an unwind does, the child is still resident, so the drop lowers
/// nothing: it hands the stop to a fallback stop (`State.fallback_stop`, in its
/// kill phase), preserving any SIGKILL already sent and any armed reap deadline.
/// Its confirmed exit lowers the count. Lowering it on unwind would let a start
/// launch a second child beside the unreaped one.
pub(super) struct StopEnded {
    /// A `Weak`: a `Shared` that has gone needs no count lowered.
    pub(super) shared: Weak<Shared>,
    /// The child this stop ends, handed to a fallback stop on unwind.
    pub(super) process: Arc<Mutex<Child>>,
    /// The pid of the child this stop ends, which keys its overdue record.
    pub(super) process_id: u32,
    /// The stop's policy, so a fallback stop carries on under the same seams.
    pub(super) policy: ReapPolicy,
    /// Committed by each kill-phase look, so an unwind cannot send a second SIGKILL.
    pub(super) signalled: bool,
    /// Armed after the first kill-phase look and carried unchanged across an unwind.
    pub(super) reap_deadline: Option<Instant>,
    /// Set by the stop thread once the child's exit is confirmed.
    pub(super) reaped: bool,
}
