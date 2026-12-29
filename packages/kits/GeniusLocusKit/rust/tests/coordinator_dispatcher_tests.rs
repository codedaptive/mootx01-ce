// coordinator_dispatcher_tests.rs — force tests for the
// CoordinatorDispatcher wiring.
//
// These tests verify that scheduler emissions routed through the
// CoordinatorDispatcher reach the real EstateCoordinator verb
// surface, not the NoopDispatcher stub. Three invariants are
// enforced:
//
//   1. Propose landing   — a Propose emission routed through the lane
//      files a Proposal that is subsequently queryable via
//      coord.recall_proposals().
//
//   2. Associate landing — an Associate emission routed through the
//      lane files an Association that is subsequently queryable via
//      coord.recall_associations().
//
//   3. Error propagation — a verb failure (stale handle) is recorded
//      as RouteFailed, not silently swallowed.
//
//   4. Lane ordering     — three sequentially-enqueued Propose
//      emissions land in submission order (drain preserves FIFO).
//
// Swift parity: these scenarios mirror the Swift
// SchedulerDispatcher integration path described in Brain/SchedulerDispatcher.swift:
// `dispatchPropose` calls `kit.propose(handle, frame, now: now)` and
// `dispatchAssociate` calls `kit.associate(handle, frame, now: now)`. A
// success records `.routed`; `VerbError.notSupportedByEstate`
// records `.routedButVerbStubbed`; anything else records
// `.routeFailed`.

mod lane_ordering;
mod route_outcomes;
mod sqlite_durability;
mod support;
mod verb_landing;
