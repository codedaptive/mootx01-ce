---
title: IntellectusLib Interface
version: 1.3.0
status: active
date: 2026-11-08
description: Public API surface for IntellectusLib in both the Swift and Rust ports.
spec_type: protocol
authors: MOOTx01 maintainers
package: IntellectusLib
languages: [swift, rust]
relates_to:
  - INTELLECTUSLIB_SPEC.md
purpose: |
  Public API surface of IntellectusLib in both ports: StatSample,
  EventKind, StatsSink, NoOpSink, RecentWindowSink, Intellectus global
  Interface, and the short-circuit report API. The companion SPEC carries the behavioral
  contracts (invariants I-1…I-8, including § 9).
---

# IntellectusLib Interface

## § 1: Package layout

**Swift:** `packages/libs/IntellectusLib/`

- `Sources/IntellectusLib/StatSample.swift`: `StatSample` enum, `EventKind` enum
- `Sources/IntellectusLib/StatsSink.swift`: `StatsSink` protocol, `NoOpSink`
- `Sources/IntellectusLib/RecentWindowSink.swift`: `RecentWindowSink`
  (bounded recent-window sink)
- `Sources/IntellectusLib/Intellectus.swift`: `_IntellectusHolder` (internal),
  `_intellectus` singleton (internal), `Intellectus` public Interface
- `Tests/IntellectusLibTests/IntellectusLibTests.swift`: 23 conformance tests
  plus 13 `StatSample` equality tests (36 tests in 10 suites)
- `Package.swift`: zero-dependency manifest (Foundation and Synchronization,
  system modules, only)

**Rust:** `packages/libs/IntellectusLib/rust/`

- `src/lib.rs`: crate `intellectus-lib`: module re-exports + `report!` macro
- `src/sample.rs`: `StatSample` enum, `EventKind` enum
- `src/sink.rs`: `StatsSink` trait, `NoOpSink`
- `src/window.rs`: `RecentWindowSink` (bounded recent-window sink)
- `src/holder.rs`: `IntellectusHolder` (per-instance state; re-exported `pub`
  from `lib.rs`, so public crate surface. Hosts use the `Intellectus` facade;
  tests use the holder for isolated state)
- `src/global.rs`: `Intellectus` public Interface
- `tests/intellectus_lib_tests.rs`: 24 conformance tests, 13 `StatSample`
  equality tests and 1 compile-time `Send + Sync` check (38), plus 4 doc-tests
- `Cargo.toml`: zero-dependency manifest (std only)

## § 2: Public types

### `StatSample`

The telemetry datum. See SPEC § 4 for field semantics.

**Swift:**

```swift
public enum StatSample: Sendable, Equatable {
    case metric(
        name: String,
        value: Double,
        tags: [String: String],
        ts: Double
    )
    case event(
        kind: EventKind,
        nounType: Int,
        rowID: String,
        estate: String,
        ts: Double
    )
    // Computed property
    public var ts: Double { get }
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum StatSample {
    Metric {
        name: String,
        value: f64,
        tags: HashMap<String, String>,
        ts: f64,
    },
    Event {
        kind: EventKind,
        noun_type: i64,
        row_id: String,
        estate: String,
        ts: f64,
    },
}

impl StatSample {
    pub fn metric(name: String, value: f64, tags: HashMap<String,String>, ts: f64) -> Self
    pub fn event(kind: EventKind, noun_type: i64, row_id: String, estate: String, ts: f64) -> Self
    pub fn ts(&self) -> f64
}
```

Swift `StatSample` conforms to `Sendable, Equatable` (synthesized), and Rust
`StatSample` derives `Debug, Clone, PartialEq`. Equality is field-wise: two
samples are equal when their variant and every field match. Tag maps compare
without regard to insertion order. A `NaN` in `value` or `ts` makes a sample
unequal to itself in both ports, as IEEE 754 specifies. Swift adds no
`Hashable`. Rust adds no `Eq`, because `f64` equality is not reflexive for `NaN`.

### `EventKind`

The verb class for estate events. See SPEC § 4.3.

**Swift:**

```swift
public enum EventKind: String, Sendable, Hashable, CaseIterable {
    case capture   // rawValue: "capture"
    case think     // rawValue: "think"
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventKind {
    Capture,
    Think,
}

impl EventKind {
    pub fn as_str(&self) -> &'static str  // "capture" or "think"
}
```

### `StatsSink`

Receiver protocol/trait. See SPEC § 5.

**Swift:**

```swift
public protocol StatsSink: Sendable {
    func receive(_ sample: StatSample)
}
```

**Rust:**

```rust
pub trait StatsSink: Send + Sync {
    fn receive(&self, sample: StatSample);
}
```

### `NoOpSink`

The default discard implementation. See SPEC § 6 (I-6).

**Swift:**

```swift
public struct NoOpSink: StatsSink {
    public static let shared: NoOpSink
    public init()
    @inline(__always)
    public func receive(_ sample: StatSample)  // discards immediately
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Default)]
pub struct NoOpSink;

impl StatsSink for NoOpSink {
    #[inline(always)]
    fn receive(&self, _sample: StatSample)  // discards immediately
}
```

### `RecentWindowSink`

A `StatsSink` decorator that retains a **bounded** ring buffer of the most
recent samples and optionally forwards each sample to a wrapped inner sink.
This is the in-process "recent window" the resident observer program exposes
(SPEC § 9, I-8). The window holds at most `capacity` samples; on overflow the
oldest is evicted (FIFO). Zero dependencies (Foundation `NSLock` / std `Mutex`).

**Swift:**

```swift
public final class RecentWindowSink: StatsSink, @unchecked Sendable {
    public let capacity: Int
    /// `forward` receives every sample AFTER it is recorded in the window.
    public init(capacity: Int, forward: (any StatsSink)? = nil)
    public func receive(_ sample: StatSample)
    /// Point-in-time copy, oldest first (≤ capacity samples).
    public func snapshot() -> [StatSample]
    /// Samples currently retained (0...capacity).
    public var count: Int { get }
    /// Total received since construction, ignoring eviction (≥ count).
    public var totalReceived: Int { get }
}
```

**Rust:**

```rust
pub struct RecentWindowSink { /* capacity + Option<Arc<dyn StatsSink>> + Mutex ring */ }

impl RecentWindowSink {
    pub fn new(capacity: usize, forward: Option<Arc<dyn StatsSink>>) -> Self
    pub fn capacity(&self) -> usize
    pub fn snapshot(&self) -> Vec<StatSample>   // oldest first
    pub fn count(&self) -> usize
    pub fn total_received(&self) -> usize
}
impl StatsSink for RecentWindowSink {
    fn receive(&self, sample: StatSample)
}
```

Both ports: `capacity` clamps to a minimum of 1; the forward sink runs OUTSIDE
the internal lock (SPEC I-7 discipline); `receive` is safe under concurrency.

## § 3: Global Interface: `Intellectus`

The public API entry point for hosts and substrate callers. See SPEC §§ 3, 6.

**Swift:**

```swift
public enum Intellectus {
    /// Replace the installed sink. Thread-safe via NSLock (sink lock only).
    public static func install(sink: any StatsSink)

    /// Enable or disable the telemetry gate. Default: false.
    public static func setEnabled(_ enabled: Bool)

    /// Whether monitoring is currently enabled. Thread-safe.
    public static var isEnabled: Bool { get }

    /// Short-circuit emission. Payload autoclosure is NEVER evaluated
    /// when isEnabled is false. (SPEC I-2, I-3)
    @inline(__always)
    public static func report(_ make: @autoclosure () -> StatSample)
}
```

**Rust:**

```rust
pub struct Intellectus;

impl Intellectus {
    /// Replace the installed sink. Thread-safe via Mutex.
    pub fn install(sink: Arc<dyn StatsSink>)

    /// Enable or disable the gate. Default: false.
    pub fn set_enabled(enabled: bool)

    /// Whether monitoring is currently enabled.
    pub fn is_enabled() -> bool

    /// Internal: deliver a pre-constructed sample (called by report! macro).
    #[doc(hidden)]
    pub fn report_sample(sample: StatSample)
}
```

## § 4: Short-circuit emission API

The primary entry point for substrate callers. This is the whole point of
the library: the payload must never be constructed when monitoring is off.

**Swift:** `@autoclosure` parameter, any expression passed to `Intellectus.report(_:)` is
automatically wrapped in a closure by the compiler.

```swift
// Payload expression never evaluated when off:
Intellectus.report(.metric(
    name: "locus.capture.latency_ms",
    value: elapsed * 1000,
    tags: ["kit": "LocusKit"],
    ts: Date().timeIntervalSince1970
))
```

**Rust:** `report!` macro, block expression argument.

```rust
// Block is never evaluated when off:
report!({
    StatSample::metric(
        "locus.capture.latency_ms".into(),
        elapsed.as_secs_f64() * 1000.0,
        [("kit".to_string(), "LocusKit".to_string())].into(),
        ts,
    )
});
```

Also available as a function for use when a sample has already been constructed:

```rust
// report_sample performs its own enabled gate check and discards when
// monitoring is disabled — a direct call when disabled is a no-op.
// The manual is_enabled() guard shown here is an optional optimisation:
// it avoids constructing the sample at all when monitoring is off.
// Omitting the guard is safe; including it preserves the short-circuit
// construction benefit when a sample would be expensive to build.
if Intellectus::is_enabled() {
    Intellectus::report_sample(sample);
}
```

## § 5: Per-instance holder: `_IntellectusHolder` / `IntellectusHolder`

The visibility differs between the ports. Swift `_IntellectusHolder` is
`internal` and is reached only through `@testable import`. Rust
`IntellectusHolder` is re-exported `pub` from `lib.rs` without
`#[doc(hidden)]`, so it is public crate surface. In both ports hosts use the
`Intellectus` facade, and tests use the holder for isolated per-instance
state.

**Swift:** `_IntellectusHolder`, `final class`, `@unchecked Sendable`, `Atomic<Bool>` enabled gate + NSLock-protected sink.

```swift
// Test access only:
let holder = _IntellectusHolder()
holder.install(sink: mySink)
holder.setEnabled(true)
holder.report(StatSample.metric(…))
```

**Rust:** `IntellectusHolder`, `pub struct`, `AtomicBool` + `Mutex<Arc<dyn StatsSink>>`.

```rust
// Test access:
let holder = IntellectusHolder::new();
holder.install(Arc::new(MySink));
holder.set_enabled(true);
holder.report(|| StatSample::metric(…));
```

## § 6: Swift/Rust Concordance

| Concept | Swift | Rust | Notes |
|---------|-------|------|-------|
| `StatSample` | `enum StatSample` | `enum StatSample` | Variant-for-variant parity |
| `.metric` variant | `.metric(name:value:tags:ts:)` | `StatSample::Metric { name, value, tags, ts }` | Same fields |
| `.event` variant | `.event(kind:nounType:rowID:estate:ts:)` | `StatSample::Event { kind, noun_type, row_id, estate, ts }` | Same fields, Swift camelCase, Rust snake_case |
| `EventKind` | `enum EventKind: String` | `enum EventKind` | Swift rawValue = Rust as_str() |
| `.capture` / `Capture` | `"capture"` | `"capture"` | Same string tag |
| `.think` / `Think` | `"think"` | `"think"` | Same string tag |
| `StatsSink` | `protocol StatsSink: Sendable` | `trait StatsSink: Send + Sync` | Single method `receive` |
| `NoOpSink` | `struct NoOpSink: StatsSink` | `struct NoOpSink` impl `StatsSink` | Discard, O(1) |
| `NoOpSink.shared` | `NoOpSink.shared` (static instance) | none | Swift only; Rust constructs `NoOpSink` directly or via `Default` |
| `RecentWindowSink` | `final class RecentWindowSink: StatsSink` | `struct RecentWindowSink` impl `StatsSink` | Bounded ring (FIFO evict) + optional forward; `snapshot`/`count`/`totalReceived` |
| `RecentWindowSink` capacity | `capacity: Int` (stored property) | `capacity(&self) -> usize` (method) | Clamped to ≥ 1 at construction |
| `Intellectus` | `enum Intellectus` (caseless) | `struct Intellectus` (no fields) | Namespace only |
| `install` | `Intellectus.install(sink:)` | `Intellectus::install(Arc<dyn StatsSink>)` | |
| `setEnabled` / `set_enabled` | `Intellectus.setEnabled(_:)` | `Intellectus::set_enabled(bool)` | |
| `isEnabled` / `is_enabled` | `Intellectus.isEnabled: Bool` | `Intellectus::is_enabled() -> bool` | |
| `report` (short-circuit) | `Intellectus.report(_ make: @autoclosure () -> StatSample)` | `report!(block expr)` macro | Payload never evaluated when off |
| `report_sample` | none | `Intellectus::report_sample(StatSample)` (`#[doc(hidden)]`) | Rust only; gated (no-op when disabled). Swift has no equivalent because its autoclosure `report` covers this case |
| `ts` accessor | `StatSample.ts: Double` | `StatSample::ts(&self) -> f64` | Same semantics |
| Per-instance holder | `_IntellectusHolder` (`internal`, `@testable import` only) | `IntellectusHolder` (`pub`, re-exported from `lib.rs`, public crate surface) | Hosts use the `Intellectus` facade; tests use the holder for isolated state |
| Enabled gate impl | `Synchronization.Atomic<Bool>` (.acquiring load) | `AtomicBool::load(Acquire)` | Both lock-free on the off-path |
| Sink storage | `NSLock`-protected `any StatsSink` | `Mutex<Arc<dyn StatsSink>>` | Both thread-safe; lock held only on-path |
| Off-path cost | ~1 ns (lock-free Atomic<Bool>, Apple Silicon) | <1 ns (AtomicBool, compiler-optimized) | Estimate. No suite times a single call; only the 10 000-report off-path gate (SPEC I-3) is timed |
| On-path cost | ~10–30 ns (NSLock + sink snapshot + receive) | ~10 ns (Atomic + Mutex + Arc clone + receive) | Estimate. Neither suite benchmarks the on-path; only the off-path gate (SPEC I-3) exists |

## § 7: Parity record

The concordance table in § 6 is the authoritative Swift/Rust parity record for
IntellectusLib. All public types (`StatSample`, `EventKind`, `StatsSink`,
`NoOpSink`, `RecentWindowSink`, `Intellectus`) appear there, and the `report!`
macro is documented in § 4. The per-instance holder also appears there: the
Rust `IntellectusHolder` is public crate surface, while the Swift
`_IntellectusHolder` is internal (§ 5).

`StatSample` and `EventKind` are variant-for-variant equivalent across the two
ports. The facade and sinks carry the asymmetries listed in the § 6 rows:
`NoOpSink.shared` is Swift only, `report_sample` is Rust only, and
`RecentWindowSink` exposes `capacity` as a stored property in Swift and as a
`capacity()` method in Rust.

## Changelog

### 1.3.0 -- 2026-11-08
Shared kit version with INTELLECTUSLIB_SPEC 1.3.0. Test counts are updated;
no signature changed.

### 1.2.5 -- 2026-10-24
Shared kit version with INTELLECTUSLIB_SPEC 1.2.5. No text or signature changed
here; the SPEC § 9.2 Rust `Think` emitter is corrected and the K-524 note is
removed.

### 1.2.4 -- 2026-10-24
Shared kit version with INTELLECTUSLIB_SPEC 1.2.4. No text or signature changed
here; the SPEC § 9.2 S-20 divergence note is removed because Rust
`capture_batch` now emits its `Capture` events.

### 1.2.3 -- 2026-10-24
Shared kit version with INTELLECTUSLIB_SPEC 1.2.3. No text or signature changed
here; the SPEC § 9.2 divergence notes gained their labels (K-524, S-20).

### 1.2.2 -- 2026-10-24
Shared kit version with INTELLECTUSLIB_SPEC 1.2.2. Test counts only; no public
signature changed. § 1: the Swift conformance-test count is 25 (was 24) and the
Swift total is 38 (was 37), because `eventKindEquality` joins the EventKind
conformance tests. The Rust counts are unchanged (25 conformance tests, 39 in
total, plus 4 doc-tests).

### 1.2.1 -- 2026-10-24
Shared kit version with INTELLECTUSLIB_SPEC 1.2.1. Test counts only; no public
signature changed. § 1: the Rust conformance-test count is 25 (was 24) and the
Rust total is 39 (was 38), because `event_kind_case_count` joins the EventKind
conformance tests. The Swift line stays at 24 conformance tests and 37 in total.

### 1.2.0 -- 2026-10-18
Shared kit version with INTELLECTUSLIB_SPEC 1.2.0, bumped MINOR for the additive
equality capability (VERSIONING.md § 3.3; § 5 rule 6). § 2: `StatSample` gains
equality. The Swift declaration reads `Sendable, Equatable` (synthesized) and the
Rust derive reads `Debug, Clone, PartialEq`. The paragraph stating that neither
port had equality is replaced with the per-port conformance, the field-wise
definition (tag maps compare without regard to insertion order), the rule that a
`NaN` in `value` or `ts` compares unequal in both ports, and the absence of
`Hashable` (Swift) and `Eq` (Rust). No other public signature changed. § 1:
the test-file counts now include the 13 equality tests in each port and the
Rust compile-time `Send + Sync` check (Swift 37, Rust 38 plus 4 doc-tests).

### 1.1.0 -- 2026-10-14
Synced to the code; version aligned with INTELLECTUSLIB_SPEC 1.1.0.
Front matter: `RecentWindowSink` added to the surface list. § 2: Rust blocks show
the real derives (`StatSample` `Debug, Clone`; `EventKind`
`Debug, Clone, PartialEq, Eq, Hash`) and a note that neither port's `StatSample`
has equality. § 1, § 5, § 6: holder visibility corrected (Swift
`_IntellectusHolder` is internal; Rust `IntellectusHolder` is public crate
surface; hosts use the facade, tests use the holder). § 6: rows added for
`NoOpSink.shared`, `report_sample` and `RecentWindowSink` capacity; the on-path
cost row is labelled an estimate, not a measurement.
Post-flight corrections, same release: § 1: the Swift manifest depends on
Foundation and Synchronization (system modules) only. § 6: the off-path cost row
is labelled an estimate. § 7: `RecentWindowSink` added to the public types; the
holder entry states the per-port visibility; the blanket variant-for-variant
claim is narrowed to `StatSample` and `EventKind`, with the facade asymmetries
named.

### 1.0.1 -- 2026-07-16
§ 4 direct-call note corrected: `report_sample` performs its own enabled gate check
and discards when disabled; the manual `is_enabled()` guard is an optional construction
optimisation, not a correctness requirement.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.
