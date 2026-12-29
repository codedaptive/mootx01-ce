// `NoopDispatcher`: the test-only stub dispatcher that acknowledges every
// emission as `routed_but_verb_stubbed`.

use super::Dispatcher;
use crate::brain::scheduler::api::*;

/// Test-only stub dispatcher. Every propose/associate call is acknowledged but
/// reported as `routed_but_verb_stubbed`, so tests that verify scheduling
/// mechanics (ordering, emission counting, concurrency policy) can run without
/// a live estate.
///
/// NOT wired in any production path: the production dispatcher is
/// `CoordinatorDispatcher`. Compiled out of the production binary: gated behind
/// `#[cfg(any(test, feature = "test-seams"))]` so it leaves the public API in
/// shipped builds. The integration tests (`tests/scheduler_parity.rs` and the
/// other files listed in `tests/main.rs`) reach it as `SchedulerNoopDispatcher`
/// through the `test-seams` feature: the crate's one test program,
/// `[[test]] name = "main"`, requires `test-seams` and `developer`, and
/// `[package.metadata.moot-test]` lists both for moot-test runs. Same technique
/// as the recall/encode degradation seams.
#[cfg(any(test, feature = "test-seams"))]
pub struct NoopDispatcher;

#[cfg(any(test, feature = "test-seams"))]
impl Dispatcher for NoopDispatcher {
    fn dispatch_propose(
        &self,
        _handle: &EstateHandleID,
        _frame: &ProposalFrame,
        _now_nanos: i64,
    ) -> Result<bool, String> {
        Ok(false)
    }

    fn dispatch_associate(
        &self,
        _handle: &EstateHandleID,
        _frame: &AssociationFrame,
        _now_nanos: i64,
    ) -> Result<bool, String> {
        Ok(false)
    }
}
