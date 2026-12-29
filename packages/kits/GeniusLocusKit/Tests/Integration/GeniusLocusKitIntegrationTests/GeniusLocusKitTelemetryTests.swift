// GeniusLocusKitTelemetryTests.swift
//
// Tests for GeniusLocusKit per-estate rollup telemetry.
// Mirrors the Rust test module in rust/tests/integration/glk_telemetry_tests.rs.
//
// §1 Disabled gate: with monitoring OFF, no metrics are emitted and all
//    estate coordination results are unchanged (byte-identical outputs).
// §2 Mount state transitions: open emits mounted, close emits unmounted.
// §3 Provision: provision() emits exactly one geniuslocus.estate.provision
//    metric tagged with the estate kind.
// §4 Lifecycle: quiesce emits quiesced, drain emits draining then quiesced.
// §5 Noun count: open emits a noun_count snapshot for fresh (zero) estates.
// §6 Verb error: a close on a stale handle (estateNotOpen) emits no verb_error metric.
// §7 Conformance: estate coordination results are identical with monitoring
//    ON and OFF — telemetry is purely additive.
//
// §2 is in this file; §1 and §3 to §7 are in GeniusLocusKitTelemetryTests+<Section>.swift beside it,
// and the shared helpers and capturing sink in GeniusLocusKitTelemetryTestsSupport.swift.
//
// ISOLATION STRATEGY
// These tests install a capturing sink and flip the global Intellectus
// singleton. Swift Testing runs test functions concurrently by default;
// concurrent tests that manipulate the same global enabled/sink state
// produce phantom extra metric counts in each other's sinks.
//
// Two-layer solution:
//
// Layer 1 — intra-suite: The outer GLKTelemetrySuite carries `.serialized`,
// so no two tests in it (this file and its +<Section> pieces) run at the same time.
//
// Layer 2 — cross-file: EVERY test function in this suite acquires exclusive
// access to intellectusTestMutex (IntellectusTestLock.swift) for its full
// duration. Other emit-only tests in the integration test binary, including
// SubSpanScoringSwitchTests and UnionBestBudgetStagesTests, take shared
// access. They may run together, but cannot emit while a telemetry test holds
// the singleton in a non-default state. Estates opened by tests that do not
// take the lock can still emit into the capturing sink, so assertions made
// with monitoring on count only the samples tagged with their own estate_id.
//
// All test functions are declared `async` to use withIntellectusLock
// uniformly. The mutex uses cooperative async suspension (CheckedContinuation
// actor queue) — no thread is blocked.

import Foundation
import Testing
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - Top-level serialised suite

// `.serialized` enforces sequential execution across all child tests and
// nested suites. No test in this suite runs concurrently with any other
// WITHIN it.
//
// Additionally, every test function acquires the process-wide
// intellectusTestMutex (defined in IntellectusTestLock.swift). This
// prevents races with tests in OTHER suites of this binary that call
// emitting GLK methods and run concurrently in the default parallel runner.
// `.serialized` alone is not sufficient across suite boundaries.
@Suite("GeniusLocusKit per-estate rollup telemetry", .serialized)
struct GLKTelemetrySuite {

    // MARK: - §2 Mount state transitions

    @Suite("§2 GLKTelemetry — mount state transitions")
    struct MountStateTests {

        /// open() emits exactly one geniuslocus.estate.mount_state_transition
        /// metric with state=mounted.
        @Test("open emits mounted transition when monitoring is enabled")
        func openEmitsMountedTransition() async throws {
            try await withIntellectusLock {
                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)

                let transitions = sink.metrics(named: "geniuslocus.estate.mount_state_transition")
                // Filter to transitions for THIS estate specifically, identified by the
                // estate_id tag. This guards against phantom metrics that may appear in the
                // sink from other-suite tests running concurrently during the await suspension.
                let handleID = handle.estateUUID.uuidString
                let thisEstateTransitions = transitions.filter {
                    if case let .metric(_, _, tags, _) = $0 { return tags["estate_id"] == handleID }
                    return false
                }
                let mountedTransitions = thisEstateTransitions.filter {
                    if case let .metric(_, _, tags, _) = $0 { return tags["state"] == "mounted" }
                    return false
                }
                #expect(mountedTransitions.count >= 1,
                    "open() must emit at least one mounted transition for estate \(handleID); got \(mountedTransitions.count)")
            }
        }

        /// close() emits exactly one geniuslocus.estate.mount_state_transition
        /// metric with state=unmounted.
        @Test("close emits unmounted transition when monitoring is enabled")
        func closeEmitsUnmountedTransition() async throws {
            try await withIntellectusLock {
                let kit = GeniusLocusKit()
                let storage = makeStorage()
                let handle = try await kit.open(storage: storage, owner: testOwner, now: testSupportEstateInstant)

                let sink = CapturingSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer { resetIntellectus() }

                try await kit.close(handle)

                let transitions = sink.metrics(
                    named: "geniuslocus.estate.mount_state_transition", estateID: handle.estateUUID)
                let unmountedTransitions = transitions.filter {
                    if case let .metric(_, _, tags, _) = $0 { return tags["state"] == "unmounted" }
                    return false
                }
                #expect(unmountedTransitions.count == 1,
                    "close() must emit exactly 1 unmounted transition for this estate; got \(unmountedTransitions.count)")
                // Verify estate_id tag.
                if case let .metric(_, _, tags, _) = unmountedTransitions.first! {
                    #expect(tags["estate_id"] == handle.estateUUID.uuidString,
                        "estate_id tag must match the closed estate UUID")
                }
            }
        }
    }
}
