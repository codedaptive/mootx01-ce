// ShadowGenerationLifecycleTests.swift
//
// Tests for the shadow-generation vector lifecycle.
//
// Each test asserts the governing invariant:
//   Every vectors row is at its model's serving_generation, or at its model's
//   CURRENTLY ACTIVE shadow generation. No third state exists.
//
// Test cases, labelled by the prefix used in each @Test name:
//
//   A1a — abandon deletes the shadow generation's rows and leaves every
//          serving-generation row intact and queryable.
//   A1b — abandon is idempotent (second call deletes nothing).
//   A1c — after begin → write → abandon, no row exists at a generation that is
//          neither serving nor an active shadow.
//   A2  — begin over a pre-existing abandoned 'building' shadow leaves no rows
//          from the stale generation on disk.
//   A3a — reclaim keeps a 'building' shadow begun by a prior process
//          instance; an explicit abandon ends it.
//   A3b — reclaim does NOT remove a shadow this process instance began.
//   A4a — reconcileModelVectors rows are visible to a read after a successful
//          swap.
//   A4b — reconcileModelVectors during an open shadow build does not delete
//          serving-generation rows.
//
// This file declares the suite. Its cases live in extensions, one file per
// behaviour: +Abandon, +BeginAndReclaim, +Reconcile and +GenerationCount. The
// SQLite helpers both suites share are in +Fixtures. The reopen cases are the
// second suite, ShadowGenerationReopenTests (ShadowGenerationReopenTests.swift).

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite

@Suite("ShadowGenerationLifecycle", .serialized, .scratchDirectory)
struct ShadowGenerationLifecycleTests {
}
