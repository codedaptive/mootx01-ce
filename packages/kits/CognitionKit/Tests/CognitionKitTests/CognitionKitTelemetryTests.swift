// CognitionKitTelemetryTests.swift
//
// Tests for CognitionKit self-report telemetry.
// Mirrors the Rust test module in rust/tests/cognitionkit_telemetry_tests.rs.
//
// Disabled gate: with monitoring OFF, no metric is emitted and
//    recipe results are unchanged.
// GroundedSynthesis emissions: recipe-start and recipe-complete pair
//    per run invocation; step_count tag equals recalled drawer count.
// MigrationBenchmark emissions: start + complete pair per run
//    invocation; step_count tag equals plan count; a refused input (empty or
//    over-cap plans) emits nothing.
// Conformance: selected observable fields (drawer count, winner plan name,
//    ranking count) are identical with monitoring ON and OFF.
//
// This file holds the top-level suite. Each nested suite is in its own
// CognitionKitTelemetrySuite+<Suite>.swift extension; the sink is in
// CapturingSink.swift and each shared helper in its own file: resetIntellectus.swift,
// telemetryNow.swift, telemetryCaptureNow.swift, makeEstate.swift,
// groundedSynthesis.swift and migrationBenchmark.swift.
//
// ISOLATION STRATEGY
// These tests install a capturing sink and flip the global Intellectus
// singleton. Swift Testing runs test functions concurrently by default;
// concurrent tests that manipulate the same global enabled/sink state
// produce phantom extra metric counts in each other's sinks.
//
// Two-layer solution:
//
// Layer 1 — intra-suite: The outer CognitionKitTelemetrySuite carries
// `.serialized`, so no two tests in it or its nested suites run at the same time.
//
// Layer 2 — cross-file: Every test in the suite holds withCognitionLock exclusively
// while it installs the sink, sets the enabled flag, runs the recipe and
// inspects the capture. Emitting tests in other suites use
// withSharedCognitionLock: they may run together, but never while a
// telemetry test holds the lock exclusively. Both helpers use the
// process-wide cognitionTestMutex in cognitionTestMutexInstance.swift and suspend
// cooperatively without blocking a thread.
// Rust tests use crate::serial::global_lock (rust/tests/serial/mod.rs).
//
// Keystones, ConstellationLens and Bias run on RecipeEstateReadsFake, with no
// estate. The recipe-run tests of GroundedSynthesis and MigrationBenchmark set
// the recipe's hook (`hybridRecallHook`, `deriveBranchHook`) and pass an
// unopened GeniusLocusKit: the metrics they count are CognitionKit's own.
// The two §5b tests count NeuronKit hybridRecall's own recall metric, which a
// hook would bypass, so they open an in-memory estate; they open and fill it
// before the exclusive lock, under the shared one (makeEstate).

import Testing

// MARK: - Top-level serialised suite

// `.serialized`: every test in it replaces the process-wide Intellectus sink
// and sets its enabled flag, so the suite runs its tests, nested suites
// included, one at a time.
//
// Each test also holds withCognitionLock exclusively around its sink install,
// run and inspection. Other suites use withSharedCognitionLock for emitting
// tests, allowing those tests to run together but excluding them while
// telemetry holds the lock. `.serialized` alone is not sufficient across
// suite boundaries.
@Suite("CognitionKit Telemetry (cp-cognitionkit-report)", .serialized)
struct CognitionKitTelemetrySuite {}
