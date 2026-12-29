// Intellectus.swift
//
// The global telemetry facade: installed sink, enabled flag, and the
// short-circuit `report(_:)` API that is the library's primary call site.
//
// The holder behind it, and its threading model, are in `_IntellectusHolder.swift`.

import Foundation

// MARK: - Global holder

/// The singleton `_IntellectusHolder` instance. Module-internal.
/// All public API routes through the `Intellectus` enum below.
let _intellectus = _IntellectusHolder()

// MARK: - Intellectus (public facade)

/// The global telemetry facade for IntellectusLib.
///
/// `Intellectus` is a stateless namespace (caseless enum). All state
/// lives in the module-internal `_intellectus` singleton.
///
/// ## Basic usage
///
/// ```swift
/// // At startup: install a real sink and enable monitoring.
/// Intellectus.install(sink: MyObserverSink())
/// Intellectus.setEnabled(true)
///
/// // In hot-path code: emit a metric.
/// // If monitoring is off, the closure is NEVER evaluated.
/// Intellectus.report(.metric(
///     name: "locus.capture.latency_ms",
///     value: elapsed * 1000,
///     tags: ["kit": "LocusKit"],
///     ts: Date().timeIntervalSince1970
/// ))
/// ```
///
/// ## Default state
///
/// Monitoring is **OFF** by default. The installed sink is `NoOpSink`.
/// No `report(_:)` call will construct a payload or call any sink
/// until the host calls `setEnabled(true)`.
public enum Intellectus {

    // MARK: - Host API

    /// Replace the installed sink with `sink`.
    ///
    /// Thread-safe. Takes effect for all subsequent `report(_:)` calls.
    /// The previous sink is discarded immediately.
    ///
    /// Install before calling `setEnabled(true)` to avoid a window
    /// where monitoring is on but the real sink is not yet installed.
    ///
    /// - Parameter sink: Any `StatsSink`-conforming type.
    public static func install(sink: any StatsSink) {
        _intellectus.install(sink: sink)
    }

    /// Enable or disable the global telemetry gate.
    ///
    /// When `false` (the default), every `report(_:)` call is a
    /// no-op — the payload autoclosure is never evaluated. Set to
    /// `true` when the host has installed a real sink and is ready
    /// to receive samples.
    ///
    /// A resident daemon owns this gate and may flip it at runtime, so a
    /// monitoring toggle can take effect without a process restart.
    ///
    /// - Parameter enabled: `true` to start receiving samples; `false`
    ///   to stop (samples are discarded from this call forward).
    public static func setEnabled(_ enabled: Bool) {
        _intellectus.setEnabled(enabled)
    }

    /// Whether monitoring is currently enabled. Lock-free atomic load.
    public static var isEnabled: Bool {
        _intellectus.isEnabled
    }

    // MARK: - Emission

    /// Emit a telemetry sample — with short-circuit evaluation.
    ///
    /// The `@autoclosure` is evaluated **only** if `isEnabled` is
    /// `true`. When monitoring is disabled the payload is never
    /// constructed, no allocation occurs, and the sink is never called.
    ///
    /// Off-path cost when disabled: one lock-free `Atomic<Bool>` load +
    /// branch. No lock acquisition on the off-path.
    ///
    /// ```swift
    /// // The .metric(...) expression is never evaluated when off.
    /// Intellectus.report(.metric(
    ///     name: "vector.search.hits",
    ///     value: Double(hits),
    ///     tags: [:],
    ///     ts: now
    /// ))
    /// ```
    ///
    /// - Parameter make: Autoclosure constructing the `StatSample`.
    ///                   Not evaluated when `isEnabled` is `false`.
    @inline(__always)
    public static func report(_ make: @autoclosure () -> StatSample) {
        _intellectus.report(make())
    }
}
