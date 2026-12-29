// GlobalConcurrencyGates.swift
//
// The two process-wide concurrency gates share this file: they are one family
// (the HTTP transport's default gates, normal and SSE), each sized from the
// environment on first access.

import Foundation
import ServingLib

/// The process-wide concurrency gate. A single shared instance so all
/// accepted connections respect the same cap regardless of how many
/// HTTPServer instances are created (tests create many short-lived ones,
/// but production runs one).
///
/// `maxConcurrent` and `maxQueued` can be overridden at process start
/// via `MOOTX01_HTTP_MAX_CONCURRENT` and `MOOTX01_HTTP_MAX_QUEUED`
/// before the gate is first accessed. After first access the values
/// are frozen; the gate does not re-read the environment.
public let globalConcurrencyGate: ConcurrencyGate = {
    let env = ProcessInfo.processInfo.environment
    let maxC = env["MOOTX01_HTTP_MAX_CONCURRENT"].flatMap(Int.init) ?? 64
    let maxQ = env["MOOTX01_HTTP_MAX_QUEUED"].flatMap(Int.init) ?? 256
    // Clamp to sane bounds: at least 1 concurrent, at most 1024; queue at most 4096.
    let clampedC = min(max(maxC, 1), 1024)
    let clampedQ = min(max(maxQ, 0), 4096)
    return ConcurrencyGate(maxConcurrent: clampedC, maxQueued: clampedQ)
}()

/// The process-wide SSE concurrency gate. Separate from the normal
/// request/response gate so that long-lived SSE connections cannot starve
/// POST / JSON-RPC slots.
///
/// SSE connections hold a slot from THIS gate for their entire lifetime.
/// Normal requests hold a slot from `globalConcurrencyGate` only for the
/// duration of a single request/response exchange. The two pools are
/// completely independent — saturating SSE slots never queues normal
/// requests, and vice versa.
///
/// Default: 16 concurrent SSE streams, maxQueued=0 (shed immediately when
/// the cap is hit rather than queuing; SSE clients that cannot connect
/// retry on their own reconnect timer). Configurable via
/// `MOOTX01_HTTP_MAX_SSE` before first access.
public let globalSSEConcurrencyGate: ConcurrencyGate = {
    let env = ProcessInfo.processInfo.environment
    let maxC = env["MOOTX01_HTTP_MAX_SSE"].flatMap(Int.init) ?? 16
    // Clamp: at least 1, at most 256. maxQueued=0 — shed immediately; SSE
    // clients self-reconnect via EventSource retry so queuing adds no value
    // and would silently hold open sockets during backpressure.
    let clampedC = min(max(maxC, 1), 256)
    return ConcurrencyGate(maxConcurrent: clampedC, maxQueued: 0)
}()
