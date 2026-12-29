// content_pass_end.rs: `ContentPassEnd`, what the drain loop does after a pass.

use super::*;

/// What the drain loop does after a pass, once it has released the pass's
/// handles.
pub(super) enum ContentPassEnd {
    /// Claim the next batch at once.
    Spin,
    /// The store was busy: wait this long, waking on stop.
    Pause(Duration),
    /// Nothing to do, or a pass error: the idle poll.
    Idle,
}
