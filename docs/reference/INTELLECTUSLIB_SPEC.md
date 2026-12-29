---
title: IntellectusLib Specification
version: 1.3.1
status: active
date: 2026-11-13
description: "Behavioral specification for IntellectusLib: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/INTELLECTUSLIB_INTERFACE.md
---

# IntellectusLib Specification

## § 1: What this package is

IntellectusLib is a **Lib**: a zero-dependency, stateless-except-for-the-global-
holder library. It has no actors and no managed lifecycle. The global holder
is a singleton initialized lazily on first use.

IntellectusLib is the **telemetry floor** of the MOOTx01 substrate. It sits
below every other package in the dependency graph so that any package,
including the lowest substrate primitives, can emit telemetry without a
layering cycle. The packages that declare a dependency on IntellectusLib (in
both their `Package.swift` and their `rust/Cargo.toml`) are:

- the substrate libs SubstrateKernel, SubstrateLib and SubstrateML;
- ObserverSink;
- the kits PersistenceKit, LocusKit, SynapseKit, CorpusKit, NeuronKit,
  QueueKit, CognitionKit, GeniusLocusKit and AriaMcpKit.

The apps moot-mgr and moot-bridge also depend on IntellectusLib, through
their `Package.swift` only (Swift only; no Rust dependency).

SubstrateTypes does not depend on IntellectusLib. IntellectusLib itself is the
dependency-free leaf at the bottom of the graph.

## § 2: Scope

This specification defines:

- The `StatSample` data model: the metric variant and the event variant
- The `StatsSink` protocol/trait and the `NoOpSink` default implementation
- The `RecentWindowSink` bounded recent-window sink (§ 9, I-8)
- The global holder's state machine: installed sink + enabled flag
- The short-circuit reporting API (`report(_:)` / `report!`)
- The threading model for both Swift and Rust implementations
- The off-path performance invariant (I-3)

This specification does NOT define:

- Any transport or serialization (a transport sink is a host concern)
- The observer **program** (the env/flag-driven enable loop): that lives in
  `AriaResident.Observer`; IntellectusLib provides only the window primitive
  (`RecentWindowSink`) it installs. See the aria-mcp specification and the
  ObserverSink documentation.
- The topology worker: the `AutonomicGovernor` topology-snapshot duty runs a
  scheduled full recompute from caller-supplied reads and writes the snapshot
  that `GET /api/graph` serves. It does not read the observed stream;
  IntellectusLib only carries the `event` variant (§ 4.2) that other code emits.
- Any clock reads: timestamps are always caller-supplied
- Durable batching / SQLite persistence: that is ObserverSink's
  `PersistenceStatsSink`, which `RecentWindowSink` may forward to.

## § 3: Invariants

### I-1: Zero dependencies

IntellectusLib depends on NOTHING in the repo. Swift depends on Foundation
and Synchronization (system modules) only; Rust depends on `std` only.
No substrate crate (`substrate-types`, `substrate-kernel`, etc.) may be
imported.

This invariant is what allows the lowest substrate packages to depend on
IntellectusLib without a cycle.

### I-2: Short-circuit evaluation

When `Intellectus.isEnabled` / `Intellectus::is_enabled()` is `false` (the
default), the payload expression passed to `report(_:)` / `report!` is
**never evaluated**. No closure body runs. No allocation occurs. No sink
is called.

An implementation that evaluates the payload even once when disabled fails
this invariant. The conformance tests verify this with a side-effect counter:
the counter must stay zero across 1 000 disabled reports.

### I-3: Off-path cost

The disabled `report` call must cost no more than:

- **Swift**: one `Atomic<Bool>.load(.acquiring)` + conditional branch.
  Estimate: ~1 ns on Apple Silicon (lock-free, no mutex on the off-path).
  Not measured; no suite times a single call.
- **Rust**: one `AtomicBool::load(Acquire)` + conditional branch.
  Estimate: <1 ns on Apple Silicon (compiler-optimized in release mode).
  Not measured; no suite times a single call.

No lock acquisition on the off-path, no memory allocation, no heap access
beyond the atomic load itself. Both ports are lock-free on the disabled path.

The suites do not time a single call. What both suites enforce is a gate:
10 000 disabled reports on a per-instance holder must complete in under
10 ms. Swift: `disabledReportThroughput` (on `_IntellectusHolder`) in
`Tests/IntellectusLibTests/IntellectusLibTests.swift`. Rust:
`disabled_report_throughput` (on `IntellectusHolder`) in
`rust/tests/intellectus_lib_tests.rs`.

### I-4: Caller-supplied timestamps

`StatSample` carries a `ts` field (epoch seconds as `Double`/`f64`).
IntellectusLib **never reads a clock**. The caller supplies `ts`. This
maintains determinism and testability: a test can pass any `ts` value
without mocking a clock.

### I-5: Thread safety

The global holder is safe to call from any thread. Concurrent calls to
`install`, `setEnabled`, and `report` must not corrupt state, deadlock,
or crash. Both implementations use `Atomic<Bool>` / `AtomicBool` for the
enabled gate (lock-free reads) and a mutex (`NSLock` in Swift,
`Mutex<Arc<dyn StatsSink>>` in Rust) for the sink: a brief critical
section during installation and during sink snapshot in `report`.

### I-6: Default state

On first use, before any host calls:
- Monitoring is **disabled** (`isEnabled == false`).
- The installed sink is `NoOpSink`: a safe discard.

No telemetry is emitted until the host explicitly calls
`setEnabled(true)` after installing a real sink.

### I-7: Sink called outside the lock

In both ports, the installed sink's `receive` method is called
**outside** the internal lock. The lock is acquired only to snapshot the
`Arc<dyn StatsSink>` / `any StatsSink` reference. This prevents a lock
inversion if the sink implementation itself acquires any lock.

`RecentWindowSink` follows the same discipline: it holds its ring-buffer lock
only for the O(1) buffer mutation and calls its `forward` sink outside that lock.

### I-8: RecentWindowSink is bounded

`RecentWindowSink` retains at most `capacity` samples. On overflow the OLDEST
sample is evicted (FIFO). The window's memory is O(capacity) regardless of how
many samples are received. `capacity` is fixed at construction and clamped to a
minimum of 1. The conformance tests verify the bound holds under overflow and
under concurrent receive: `count` never exceeds `capacity` while `totalReceived`
counts every sample.

## § 4: StatSample model

### § 4.1 Metric variant

A named floating-point measurement:

| Field  | Type              | Semantics                                         |
|--------|-------------------|---------------------------------------------------|
| `name` | String            | Dot-separated metric name, e.g. `"locus.capture.latency_ms"` |
| `value`| Double / f64      | The measured quantity (count, duration, rate, …)  |
| `tags` | [String: String]  | Arbitrary key-value context                       |
| `ts`   | Double / f64      | Caller-supplied epoch seconds (never clock-read)  |

### § 4.2 Event variant

An estate event emitted by the producers described in § 9.2:

| Field       | Type      | Semantics                                              |
|-------------|-----------|--------------------------------------------------------|
| `kind`      | EventKind | The verb class: `capture` or `think`                   |
| `nounType`  | Int / i64 | The NounType ordinal (cast from SubstrateTypes.NounType at call site) |
| `rowID`     | String    | The row UUID string from the estate                    |
| `estate`    | String    | The estate identifier string                           |
| `ts`        | Double / f64 | Caller-supplied epoch seconds                       |

### § 4.3 EventKind

Two cases only, pinned by the conformance tests in both ports:

| Case      | Swift rawValue | Rust as_str() |
|-----------|---------------|---------------|
| `capture` | `"capture"`   | `"capture"`   |
| `think`   | `"think"`     | `"think"`     |

Both conformance suites pin the count to exactly 2 cases. Adding a third
case requires a spec update.

## § 5: StatsSink contract

A `StatsSink` conformer:

1. Must be `Sendable` (Swift) / `Send + Sync` (Rust).
2. Must implement a single method: `receive(_ sample: StatSample)` / `fn receive(&self, sample: StatSample)`.
3. Should be non-blocking in `receive`. Long work belongs in the sink's own
   queue, not in the `receive` body.
4. Must tolerate concurrent calls to `receive` from multiple threads
   (because the host may have multiple substrate kits emitting concurrently).
5. Is not responsible for the enabled gate. The gate lives in the facade
   (`Intellectus.report(_:)` / `report!`), not in the sink: a direct call to a
   sink's `receive` always delivers. `RecentWindowSink` records every direct
   `receive` call whatever the gate says. The Rust
   `Intellectus::report_sample` (`#[doc(hidden)]`) is part of the facade and
   checks `is_enabled()` itself, so a direct call to it while monitoring is
   disabled is a no-op.

## § 6: Global holder state machine

```
Initial state:  { enabled: false, sink: NoOpSink }

Transitions:
  install(sink)   →  { enabled: unchanged, sink: new_sink }
  setEnabled(true)  →  { enabled: true,  sink: unchanged }
  setEnabled(false) →  { enabled: false, sink: unchanged }

Emission:
  report(make):
    if enabled: evaluate make(), call sink.receive()
    if disabled: return immediately (make NOT evaluated)
```

The state machine is intentionally minimal. There is no "uninstalled" state
and no error path: the holder is always valid.

## § 7: Conformance requirements

An implementation of IntellectusLib must pass all tests in the reference
test suite. The names listed in this section and in § 10 are the Rust test
function names (`rust/tests/intellectus_lib_tests.rs`); § 11 maps each one to
its Swift counterpart where one exists.

| Test | Requirement |
|------|-------------|
| `side_effect_counter_stays_zero_after_many_disabled_reports` | I-2 gating at scale |
| `report_macro_does_not_evaluate_expression_when_disabled` | I-2 on public API |
| `report_sample_is_noop_when_disabled` | § 5 point 5: a direct `report_sample` call while disabled is a no-op (Rust only) |
| `sink_receives_exact_metric_when_enabled` | I-2 enabled + field fidelity |
| `sink_receives_exact_event_when_enabled` | I-2 enabled + event field fidelity |
| `closure_is_evaluated_when_enabled` | I-2 enabled path: closure runs once |
| `toggle_disabled_after_enabled_stops_emission` | I-2 toggling |
| `fresh_holder_is_disabled_and_skips_evaluation` | I-2 gating: disabled; I-6 default state |
| `intellectus_holder_is_send_and_sync` | I-5: `IntellectusHolder` is `Send + Sync`, checked at compile time (Rust only) |
| `concurrent_install_and_set_enabled_do_not_crash_or_race` | I-5 thread safety |
| `metric_ts_accessor_returns_correct_value` | I-4 caller-supplied ts |
| `event_ts_accessor_returns_correct_value` | I-4 caller-supplied ts |
| `metric_with_empty_tags_is_valid` | § 4.1 edge case |
| `metric_with_populated_tags_is_valid` | § 4.1 tag map fidelity |
| `event_kind_as_str_matches_swift_raw_values` | § 4.3 parity |
| `event_kind_equality` | § 4.3 identity |
| `event_kind_case_count` | § 4.3 count |
| `disabled_report_throughput` | I-3 off-path cost gate |
| `stat_sample_metric_equal_when_all_fields_match` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_metric_ne_when_only_value_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_metric_ne_when_only_tags_differ` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_metric_ne_when_only_name_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_metric_ne_when_only_ts_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_metric_tag_insertion_order_does_not_affect_equality` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_event_equal_when_all_fields_match` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_event_ne_when_only_kind_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_event_ne_when_only_noun_type_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_event_ne_when_only_row_id_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_event_ne_when_only_estate_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_event_ne_when_only_ts_differs` | StatSample value equality (INTERFACE § 2) |
| `stat_sample_metric_ne_event_with_same_ts` | StatSample value equality (INTERFACE § 2) |

## § 8: Placement rationale

IntellectusLib is placed in `packages/libs/` (not `packages/kits/`) because:

- It produces values back to callers (samples forwarded to a sink).
- It has no actors, no lifecycle management, no ongoing autonomous work.
- The global holder is a singleton but contains no domain logic: it is a
  routing table with one entry and one flag.

The telemetry MATH layer sits below the substrate MATH layer in the
dependency graph because telemetry emission is simpler than substrate math:
it needs no types from SubstrateTypes and no kernels from SubstrateKernel.

## § 9: RecentWindowSink and the observer program

`RecentWindowSink` is a `StatsSink` that keeps a bounded ring buffer of the most
recent samples (I-8) and optionally forwards each sample to a wrapped inner sink.
It is the in-process **recent window** that the resident observer program exposes:
the live proof that emitted samples are not dead letters, a caller reads the
window back and sees the last N samples the sink received, whatever the gate said (§ 5, point 5).

### § 9.1 Surface

| Member | Semantics |
|---|---|
| `init(capacity:forward:)` / `new(capacity, forward)` | `capacity` clamps to ≥ 1; `forward` (optional) receives each sample after it is recorded |
| `receive(_:)` | Record in the ring (evict oldest if full), then call `forward` outside the lock |
| `snapshot()` | Point-in-time copy, oldest first, ≤ `capacity` samples |
| `count` / `count()` | Samples currently retained (0…capacity) |
| `totalReceived` / `total_received()` | Total received since construction, ignoring eviction (≥ count) |

### § 9.2 Where the observer program and topology worker live

IntellectusLib provides the window **primitive** only. The observer **program**,
the component that decides enablement from config (the `ARIA_MCP_OBSERVER`
env var OR the persisted stats-store monitoring flag), installs a
<!-- ARIA_MCP_OBSERVER retained as a literal runtime env-var name (a code/config identifier consumed by aria-mcp), not a product-name reference. -->
`RecentWindowSink` (forwarding to ObserverSink's `PersistenceStatsSink`), flips
`Intellectus.setEnabled(_:)`, and exposes the window for inspection, lives in
`AriaResident.Observer` (a composition concern, above this leaf library).

The **topology worker** is the `AutonomicGovernor`'s topology-snapshot duty
(NEURONKIT_SPEC § 11). On each due cadence (the first tick, then every
`MOOTX01_TOPOLOGY_CADENCE_SECONDS`, default 300 s) it reads the estate through
caller-supplied reads and runs a full topology recompute, never an incremental
one, then writes the snapshot that `GET /api/graph` serves. It skips that work
when monitoring is disabled or when its inputs fingerprint and watermark are
unchanged. It reads no StatSample or event stream. Until the first snapshot
exists, `structurePending` is true; a snapshot makes it false.

IntellectusLib only carries the `event` variant (§ 4.2). Its emitters are:

- Swift: LocusKit `Estate.capture(_: CaptureFrame)`, `Estate.captureBatch(_:)`
  (once per inserted drawer) and `Estate.capture(_: TunnelCaptureFrame)`, each
  emitting `capture`; NeuronKit `EstateDreamingSink.propose(_:now:)`, emitting
  `think` once per stored proposal, from the THETA cycle. REM-ALPHA (`pump`,
  `pumpOnEvent`) writes dreamed tunnels through the dream sink (R-284) and
  emits no event.
- Rust: locus-kit `Estate::capture`, `Estate::capture_batch` (once per inserted
  drawer) and `Estate::capture_tunnel`, each emitting `Capture`; neuron-kit
  `EstateDreamingSink::propose`, emitting `Think` once per stored proposal, from
  the THETA cycle. REM-ALPHA (`pump`, `pump_on_event`) writes dreamed tunnels
  through the dream sink (R-284) and emits no event. The
  `AutonomicGovernor` emits no event itself.

Both ports emit `think` once per stored THETA proposal and none for dreamed
tunnels; no port divergence remains in this section.

The generic `RecentWindowSink` retains those samples without reading the variant;
`ObserverSink`'s `PersistenceStatsSink` is the only reader that inspects it,
and moot-mgr reads the persisted rows back. No NeuronKit code reads events. The
topology worker itself is not hosted here.

This placement keeps I-1 intact: the window is zero-dependency (Foundation /
std only); everything that touches a store, an env var, or an estate lives above
the leaf.

## § 10: Conformance requirements (RecentWindowSink)

As in § 7, the names below are the Rust test function names; § 11 gives the
Swift counterparts.

| Test | Requirement |
|------|-------------|
| `window_records_and_snapshots_oldest_first` | § 9.1 record + snapshot order |
| `bounded_window_evicts_oldest_on_overflow` | I-8 bound + FIFO eviction |
| `capacity_clamps_to_one` | I-8 minimum capacity |
| `forward_sink_receives_every_sample` | § 9.1 forward fidelity (all samples, not just retained) |
| `empty_window_is_empty` | § 9.1 empty state |
| `window_via_gate_enabled_records_disabled_does_not` | I-2 + I-8 via the global gate |
| `concurrent_receive_is_bounded` | I-5 + I-8 bound holds under concurrency |

## § 11: Rust-to-Swift test name map

The Swift suite is `Tests/IntellectusLibTests/IntellectusLibTests.swift`.
The numbered `@Suite` labels (`§1 Gating — disabled path` … `§8 RecentWindowSink`)
are the test file's own local numbering; they are not sections of this specification.
The `StatSample equality` suite has no numbered label.
The top-level `@Suite("Process-global Intellectus", .serialized)` contains
both suites with tests that touch the process-global `Intellectus`, serializing
them against each other. Those suites also contain tests using local state.

| # | Rust test (§ 7 / § 10) | Swift function | Swift `@Test` display name |
|---|---|---|---|
| 1 | `side_effect_counter_stays_zero_after_many_disabled_reports` | `sideEffectCounterStaysZeroAfterManyDisabledReports` | "side-effect counter stays zero after many disabled reports" |
| 2 | `report_macro_does_not_evaluate_expression_when_disabled` | `publicAPIDoesNotEvaluateClosureWhenDisabled` | "public Intellectus.report does not evaluate closure when disabled" |
| 3 | `sink_receives_exact_metric_when_enabled` | `sinkReceivesExactMetricWhenEnabled` | "sink receives exact metric when enabled" |
| 4 | `sink_receives_exact_event_when_enabled` | `sinkReceivesExactEventWhenEnabled` | "sink receives exact event when enabled" |
| 5 | `closure_is_evaluated_when_enabled` | `closureIsEvaluatedWhenEnabled` | "closure IS evaluated when enabled" |
| 6 | `toggle_disabled_after_enabled_stops_emission` | `toggleDisabledAfterEnabledStopsEmission` | "toggle disabled after enabled stops emission" |
| 7 | `fresh_holder_is_disabled_and_skips_evaluation` | `freshHolderIsDisabledAndSkipsEvaluation` | "A fresh holder is disabled and skips evaluating the report" |
| 8 | `concurrent_install_and_set_enabled_do_not_crash_or_race` | `concurrentInstallAndSetEnabled` | "concurrent install and setEnabled do not crash or race" |
| 9 | `metric_ts_accessor_returns_correct_value` | `metricTsAccessor` | "metric ts accessor returns correct value" |
| 10 | `event_ts_accessor_returns_correct_value` | `eventTsAccessor` | "event ts accessor returns correct value" |
| 11 | `metric_with_empty_tags_is_valid` | `metricEmptyTags` | "metric with empty tags is valid" |
| 12 | `metric_with_populated_tags_is_valid` | `metricPopulatedTags` | "metric with populated tags is valid" |
| 13 | `event_kind_as_str_matches_swift_raw_values` | `eventKindRawValues` | "EventKind raw values match spec strings" |
| 14 | `event_kind_case_count` | `eventKindCaseCount` | "EventKind has exactly two cases: capture and think" |
| 15 | `disabled_report_throughput` | `disabledReportThroughput` | "10 000 disabled reports complete in under 10 ms" |
| 16 | `window_records_and_snapshots_oldest_first` | `recordsAndSnapshots` | "window records received samples, snapshot returns them oldest-first" |
| 17 | `bounded_window_evicts_oldest_on_overflow` | `boundedOverflowEvictsOldest` | "bounded window evicts oldest on overflow; bound holds" |
| 18 | `capacity_clamps_to_one` | `capacityClampsToOne` | "capacity clamps to a minimum of 1" |
| 19 | `forward_sink_receives_every_sample` | `forwardSinkReceivesAll` | "forward sink receives every sample after the window records it" |
| 20 | `empty_window_is_empty` | `emptyWindow` | "empty window snapshot is empty and totalReceived is zero" |
| 21 | `window_via_gate_enabled_records_disabled_does_not` | `windowViaGate` | "window installed as Intellectus sink: enabled records, disabled does not" |
| 22 | `concurrent_receive_is_bounded` | `concurrentReceiveBounded` | "concurrent receive does not crash and bound holds" |
| 23 | `event_kind_equality` | `eventKindEquality` | "EventKind cases compare equal to themselves and unequal to each other" |
| 24 | `stat_sample_metric_equal_when_all_fields_match` | `metricIdenticalIsEqual` | "metric: identical fields compare equal" |
| 25 | `stat_sample_metric_ne_when_only_value_differs` | `metricDifferentValueIsNotEqual` | "metric: differing only in value compares unequal" |
| 26 | `stat_sample_metric_ne_when_only_tags_differ` | `metricDifferentTagValueIsNotEqual` | "metric: differing only in tag value compares unequal" |
| 27 | `stat_sample_metric_ne_when_only_name_differs` | `metricDifferentNameIsNotEqual` | "metric: differing only in name compares unequal" |
| 28 | `stat_sample_metric_ne_when_only_ts_differs` | `metricDifferentTsIsNotEqual` | "metric: differing only in ts compares unequal" |
| 29 | `stat_sample_metric_tag_insertion_order_does_not_affect_equality` | `metricTagInsertionOrderIsIrrelevant` | "metric: same tag pairs inserted in a different order compare equal" |
| 30 | `stat_sample_event_equal_when_all_fields_match` | `eventIdenticalIsEqual` | "event: identical fields compare equal" |
| 31 | `stat_sample_event_ne_when_only_kind_differs` | `eventDifferentKindIsNotEqual` | "event: differing only in kind compares unequal" |
| 32 | `stat_sample_event_ne_when_only_noun_type_differs` | `eventDifferentNounTypeIsNotEqual` | "event: differing only in nounType compares unequal" |
| 33 | `stat_sample_event_ne_when_only_row_id_differs` | `eventDifferentRowIDIsNotEqual` | "event: differing only in rowID compares unequal" |
| 34 | `stat_sample_event_ne_when_only_estate_differs` | `eventDifferentEstateIsNotEqual` | "event: differing only in estate compares unequal" |
| 35 | `stat_sample_event_ne_when_only_ts_differs` | `eventDifferentTsIsNotEqual` | "event: differing only in ts compares unequal" |
| 36 | `stat_sample_metric_ne_event_with_same_ts` | `metricAndEventAreNotEqual` | "metric and event with the same ts compare unequal" |

Rows 1–36 pair one-to-one across the two ports. Both ports pin the `EventKind` case count and equality.

Rust-only tests:

- `report_sample_is_noop_when_disabled`: Swift has no `report_sample` (INTERFACE § 6).
- `intellectus_holder_is_send_and_sync`: Swift’s `_IntellectusHolder` is `@unchecked Sendable`, so a Swift compile-time check could never fail.
