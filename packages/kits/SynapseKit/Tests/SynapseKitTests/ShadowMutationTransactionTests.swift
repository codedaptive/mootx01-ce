// ShadowMutationTransactionTests.swift
//
// The shadow mutation transaction (SYNAPSEKIT 5.3.0): one PersistenceKit
// transaction around the shadow participants a caller runs together with its
// own token compare and advance.
//
// Every test opens plaintext SQLite or InMemory storage directly (R-317) and
// wraps it in `TapStorage`, which logs every row call that reaches storage and
// runs one-shot hooks inside a call. A refused call never reaches the tap, so
// "no I/O" is read from the tap's call count around the call. Ordering is
// driven by latches and holds, never by sleeps; the few waits on background
// work use a deadline-bounded poll of a test seam with `Task.yield()`. Cases run serially
// within this suite; each case creates its own tasks for the race it checks.
//
// This file declares the suite and its traits. Its 49 cases live in extensions,
// one file per behaviour: +Reentry, +ForwardReentry, +Refusals,
// +StorageRefusals, +Admission and +Fencing (admission and refusals), +Close,
// +Participants, +ParticipantSafety, +Accounting, +RebuildAccounting and
// +Publication (commit effects) and +Recovery. Shared fixtures:
// SynapseKitTestSupport+*.swift. Two more
// cases, workerRefusedDuringBoundaryResumesAfter and
// idleSubscribedWorkerNeverRefusesBoundary, wait on the real commit worker and
// are in the integration group:
// Tests/Integration/SynapseKitIntegrationTests/ShadowMutationTransactionIntegrationTests.swift.

import Testing

@Suite("Shadow mutation transaction: shadow participants in one caller transaction",
       .serialized, .scratchDirectory, .timeLimit(.minutes(1)))
struct ShadowMutationTransactionTests {
}
