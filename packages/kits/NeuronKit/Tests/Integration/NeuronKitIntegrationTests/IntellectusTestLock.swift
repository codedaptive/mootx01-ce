// IntellectusTestLock.swift
//
// Intellectus has one process-wide sink and enabled flag. Tests that install
// a sink, set the enabled flag, or read/assert singleton state (including a
// capture's samples) must hold withIntellectusLock exclusively. Keep the lock
// from sink installation and gate changes through the emitting call, sample
// inspection, and restoration, so another test cannot interfere mid-capture.
// Prepare non-emitting inputs outside that section; use shared for setup that
// may emit without changing or inspecting the singleton.
//
// Emit-only tests hold withSharedIntellectusLock. Emitting entry points include
// bradleyTerry / learnedPreference, hybridRecall, latentThemes (`nmf.factor`),
// ALPHA cycle/pump/trigger paths, maintenance cycles, THETA with a retrain hook,
// growth probe or HNSW maintenance, and BETA with HNSW maintenance. Keystones
// emits `centrality.score`; constellations emits `community.assignment`;
// graphTopology emits both over live drawers. Estate open reports metrics, and
// capture/propose report events; estate tests use withWarmSharedEstateLock so
// no holder sits through the FDC load. Shared holders may run together: a sample
// emitted under shared cannot land in a capture because the capture holds the
// lock exclusively.
//
// Governor tick/run tests also hold shared. The public init wires a THETA
// retrain hook that reports even on the no-data path; fake-backed governors may
// not emit. tick() spawns duties as detached Tasks; such tests call
// `await gov.stop()` inside the lock to join every spawned duty before release,
// on a throwing path too: a statement that can throw between the first tick
// (or run task) and the join sits in a do/catch whose catch joins, then rethrows.
// A direct scan/topology duty over no live drawers returns before SubstrateML
// emits. BETA without HNSW maintenance, OMEGA with non-emitting seams, and THETA
// without a probe, retrain hook, HNSW maintenance or emitting proposal sink
// need no lock. A pre-stopped governor's run() never ticks and needs no lock.
//
// Swift Testing's suite-level `.serialized` trait does not isolate suites
// from one another. Both lock modes suspend cooperatively without blocking
// a thread. Emitting work takes shared even when monitoring starts disabled:
// an exclusive telemetry test may enable it during an unlocked call. Paths
// proven to return before every report need no lock.
//
// Queued callers are admitted FIFO, with consecutive shared waiters batched.
// A queued exclusive waiter blocks later readers, so readers cannot starve it;
// progress still requires holders to finish. An exclusive holder excludes all
// other holders. Both helpers release on return and throw.

import Foundation
import EideticLib

/// Memoizes one off-pool FDC load for the process. Callers await the same task;
/// like GLK's OffPoolOnceLoader, a dedicated queue resumes a continuation once
/// the load finishes, leaving the cooperative pool free.
enum EstateFDCWarmup {
    static let completion = Task<Void, Never> {
        await withCheckedContinuation { continuation in
            DispatchQueue(label: "NeuronKitTests.fdc-warmup", qos: .userInitiated).async {
                EideticLib.warm()
                continuation.resume()
            }
        }
    }
}

/// Warms FDC before taking shared isolation for emitting estate work. A lock
/// holder must never sit through the FDC load: FIFO would park later shared
/// callers behind a queued exclusive capture. The unlocked warm-up is safe
/// because EideticLib and LatticeLib never report to Intellectus.
func withWarmSharedEstateLock<R>(
    _ body: () async throws -> R
) async throws -> R {
    await EstateFDCWarmup.completion.value
    return try await withSharedIntellectusLock(body)
}

// MARK: - Actor-based mutex

/// Process-wide shared/exclusive isolation for NeuronKit's Intellectus tests.
/// FIFO hand-off batches consecutive shared waiters ahead of the next writer.
final actor IntellectusTestMutex {
    private var exclusiveHeld = false
    private var sharedHolders = 0
    private var waiters: [(exclusive: Bool, continuation: CheckedContinuation<Void, Never>)] = []

    /// Allows the lock's own tests to wait until a caller is queued; not for production ordering.
    var queuedWaiterCount: Int { waiters.count }

    /// Acquire in the given mode without overtaking queued callers.
    func acquire(exclusive: Bool = true) async {
        if waiters.isEmpty && !exclusiveHeld && (!exclusive || sharedHolders == 0) {
            if exclusive { exclusiveHeld = true } else { sharedHolders += 1 }
            return
        }
        await withCheckedContinuation { continuation in
            waiters.append((exclusive, continuation))
        }
    }

    /// Release the acquired mode, admitting one writer or the next reader batch.
    func release(exclusive: Bool = true) {
        if exclusive { exclusiveHeld = false } else { sharedHolders -= 1 }
        guard !exclusiveHeld && sharedHolders == 0 else { return }
        while let next = waiters.first {
            if next.exclusive {
                guard sharedHolders == 0 else { return }
                exclusiveHeld = true
            } else {
                sharedHolders += 1
            }
            waiters.removeFirst()
            next.continuation.resume()
            if next.exclusive { return }
        }
    }
}

/// Singleton — one instance per process, shared across all test suites.
let intellectusTestMutex = IntellectusTestMutex()

// MARK: - Lock helpers

/// Runs the body under the supplied mutex in the requested mode, releasing it
/// on return or throw so callers and isolated lock tests share the same path.
func withIntellectusTestMutex<R>(
    _ mutex: IntellectusTestMutex,
    exclusive: Bool,
    _ body: () async throws -> R
) async throws -> R {
    await mutex.acquire(exclusive: exclusive)
    do {
        let result = try await body()
        await mutex.release(exclusive: exclusive)
        return result
    } catch {
        await mutex.release(exclusive: exclusive)
        throw error
    }
}

/// Exclusive: change global Intellectus state or inspect singleton/capture state.
/// Releases on both return and throw without blocking a cooperative-pool thread.
func withIntellectusLock<R>(
    _ body: () async throws -> R
) async throws -> R {
    try await withIntellectusTestMutex(intellectusTestMutex, exclusive: true, body)
}

/// Shared: emit without changing or inspecting global Intellectus state.
/// Releases on both return and throw without blocking a cooperative-pool thread.
func withSharedIntellectusLock<R>(
    _ body: () async throws -> R
) async throws -> R {
    try await withIntellectusTestMutex(intellectusTestMutex, exclusive: false, body)
}
