// ShadowSwapTests.swift
//
// Acceptance tests for the shadow-generation vector swap.
//
// Five properties prove correctness across the full swap lifecycle:
//
//   No serving gap: During a shadow build, serving queries are answered
//     from the old generation. Old generation rows remain available to readers.
//
//   Crash mid-build: If the process crashes during shadow population
//     and restarts, beginShadowGeneration on reopen allocates a new shadow
//     generation beyond the abandoned one. Abandoned rows become reclaimable.
//
//   Crash mid-publish: Three separate tests:
//     (a) interruptedFlip — a fault-injecting RowStore decorator aborts
//         the second upsert inside publishShadowGeneration's atomic transaction.
//         After rollback + close/reopen, BOTH swapped models still serve the OLD
//         generation. Discriminates because a de-transactionalized flip survives
//         the first model's update, producing a mixed-serving state that fails
//         the assertion. The registry shows both shadows still 'building' (reclaimable).
//     (b) completedFlipReopenInvariant — after a successful publish, close
//         and reopen; assert registry has shadow_generation NULL, shadow_state
//         'pending-reclaim', serving == new gen, queries return only new-gen tags.
//     (c) publishIdempotency — second publish call on a model with no active
//         shadow is a no-op (shadow_gen already NULL → skip). Separately named
//         so it does not impersonate the interrupt case.
//
//   Crash mid-reclaim: A TRUE resumability test using batchLimit.
//     First pass with batchLimit < superseded-row-count leaves rows and registry
//     intact. Close+reopen simulates a mid-reclaim kill. Second pass (unbounded)
//     deletes the REMAINDER (count2 > 0) and clears registry. Third pass deletes 0.
//
//   Post-swap coherence: After publish + reclaim, only new-generation
//     rows exist, queries return new-generation results, and the HNSW graph
//     generation matches the new serving generation.
//
// Plus: recall-unchanged asserts that items NOT in the swap batch still
// answer queries correctly. Storage-peak asserts peakShadowStorageBytes
// tracks bytes written during the shadow build. Single-write-after-swap
// asserts that a single addPayload made while the swap's graph is resident
// and no float index is built reaches that graph, for a new row and for a
// replaced vector. Load-refuses-install-while-flip-open asserts that a query-path
// HNSW load that reaches its install while a publish flip is open installs no
// graph (SPEC B-13h install guard); its flip-closed half, a flip that opened
// and closed during the load, is gate 13 in
// HNSWInstallGuardTests+PublishFlipGates.swift.
//
// This file declares the suite and its constants. Its cases live in extensions,
// one file per behaviour: +Build, +InterruptedFlip, +CompletedFlip,
// +PublishIdempotency, +CrashMidReclaim, +PostSwapCoherence, +RecallAndPeak,
// +ReadPaths, +EvictQuery, +Theta, +SingleWrite, +FlipRollback, +FlipIndexes and
// +FlipAndReclaimOverlap. Its helpers are in +Fixtures, and its fault
// decorators and hook logs in +FaultRowStore and +FaultStorage.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Suite

@Suite("Shadow swap lifecycle: build, publish, reclaim and crash recovery", .scratchDirectory)
struct ShadowSwapTests {

    static let modelID      = "swap-model-v1"
    static let altModelID   = "alt-model-v1"  // Not included in swap batch
    static let corpusCount  = 12              // Enough for deterministic test
    static let dim          = 8
}
