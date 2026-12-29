// HTTPServerCounters.swift
//
// The HTTP transport's ten module-level counters share one file because they
// are one family with one purpose: the transport's self-report
// metrics. `AriaResident.runResidentDaemon` (AriaResident+RunResidentDaemon.swift:253-262)
// loads them together and passes the values to `reportServerMetrics`
// (ServerMetricsTelemetry.swift, which emits through reportProcessResourceMetrics.swift
// and reportLatencyMetrics.swift). `recordLatencyNs`, `updateInflightHighWater`
// and the accept and serve paths in `HTTPServer` write them.

import Synchronization

// ============================================================
// MARK: - Global transport counters
//
// All counters are Atomic<Int> (lock-free) so the accept thread
// and serve tasks can update them without contention. The Atomic
// type is Sendable, requiring no isolation annotation.
//
// Counters are module-level (not on the struct) so AriaResident
// can snapshot them without an HTTPServer reference.
// ============================================================

/// Cumulative RPC calls since process start (status != 202).
/// Its value reaches `reportServerMetrics` as `server.rpc_count`.
public let globalRPCCounter: Atomic<Int> = Atomic(0)

/// Current number of requests in-flight (past the semaphore, not yet responded).
public let globalInflightCounter: Atomic<Int> = Atomic(0)

/// Cumulative 4xx responses emitted.
public let global4xxCounter: Atomic<Int> = Atomic(0)

/// Cumulative 5xx responses emitted (transport-level errors; JSON-RPC errors
/// are HTTP 200 per the spec and are NOT counted here).
public let global5xxCounter: Atomic<Int> = Atomic(0)

/// Cumulative requests shed because the accept queue was full (→ HTTP 503).
public let globalShedCounter: Atomic<Int> = Atomic(0)

/// High-water mark of simultaneous in-flight requests observed.
/// Updated with a compare-exchange loop so no request is double-counted.
public let globalInflightHighWater: Atomic<Int> = Atomic(0)

/// Cumulative sum of request service time in nanoseconds (dispatch → response
/// written). Used together with globalRPCCounter to derive mean latency.
/// Not a histogram — kept simple on purpose; p50/p95 proxies are derived
/// from the fast/mid/slow bucket counters below.
public let globalLatencyNsTotal: Atomic<Int> = Atomic(0)

/// Latency bucket counters. Three buckets cover the benchmark latency range:
///   fast (<1 ms), mid (1 ms to under 50 ms), slow (50 ms or more).
/// Updated atomically; their values reach `reportServerMetrics` as p50/p95 proxies.
public let globalLatencyBucketFast: Atomic<Int> = Atomic(0)   // <1 ms
public let globalLatencyBucketMid:  Atomic<Int> = Atomic(0)   // 1 ms to under 50 ms
public let globalLatencyBucketSlow: Atomic<Int> = Atomic(0)   // 50 ms or more
