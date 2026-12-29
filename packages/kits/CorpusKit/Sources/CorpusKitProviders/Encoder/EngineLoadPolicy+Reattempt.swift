// EngineLoadPolicy+Reattempt.swift
//
// One re-attempt from a fallback: the engine, its transient refusals
// retried, and nothing else. `EngineLoadPolicy.dueReattempt` runs it.

import CorpusKit

extension EngineLoadPolicy {
    /// One re-attempt from `placement`, a fallback of a model that asked for
    /// the engine: the engine only (a transient refusal retried), never the
    /// GPU, under either refusal rule. A load moves the model to the engine;
    /// a model that stays keeps its unit with the engine's error as the
    /// reason, as in `load`. Under the `.wait` rule a refused engine
    /// re-attempt is noted process-wide. Cancellation, or an attempt that
    /// meets the model dead (`EncoderError.modelDead`: a concurrent call
    /// marked it), leaves `placement` as it is: no reason update, nothing
    /// noted.
    ///
    /// `deadReason` is read before every attempt (each transient retry
    /// included): a non-nil reason ends the re-attempt as a `modelDead`
    /// attempt does, without calling `attempt`. It is read again after it: a
    /// model that died meanwhile returns `placement` as it is, dropping a
    /// load that finished and any reason a refusal would set (a refusal under
    /// the `.wait` rule is still noted, as it is noted when it is thrown).
    ///
    /// `attempt` runs on the caller's isolation (`nonisolated(nonsending)`),
    /// so an actor's attempt, its result and the refusal's note never leave
    /// the actor's executor.
    func reattempt<T>(
        from placement: ComputePlacement, deadReason: () -> String?,
        isolation: isolated (any Actor)? = #isolation,
        _ attempt: nonisolated(nonsending) (ComputePlacement.Unit) async throws -> T
    ) async -> EngineReattemptOutcome<T> {
        let outcome = await engineAttempt(from: placement, isolation: isolation) { unit in
            if let reason = deadReason() { throw EncoderError.modelDead(reason) }
            return try await attempt(unit)
        }
        return deadReason() == nil ? outcome : .stayed(placement)
    }

    private func engineAttempt<T>(
        from placement: ComputePlacement,
        isolation: isolated (any Actor)?, _ attempt: nonisolated(nonsending) (ComputePlacement.Unit) async throws -> T
    ) async -> EngineReattemptOutcome<T> {
        do {
            return .moved(try await retryingTransient { try await attempt(.neuralEngine) }, .neuralEngine)
        } catch is CancellationError, EncoderError.modelDead {
            return .stayed(placement)
        } catch {
            // A refused re-attempt under the wait rule bars every later GPU rung in the process, as a refused load does.
            if refusalRule == .wait, Self.isRefusal(error) { noteRefusal() }
            return .stayed(.fallback(placement.unit, reason: Self.reason(error)))
        }
    }

    /// `attempt`, retried while it throws a transient error, `tries` times in
    /// all. `attempt` runs on the caller's isolation, so an actor's attempt never
    /// leaves the actor; the backoff `sleep` may run on the pool.
    private func retryingTransient<T>(
        isolation: isolated (any Actor)? = #isolation, _ attempt: nonisolated(nonsending) () async throws -> T
    ) async throws -> T {
        var failures = 0
        while true {
            do {
                return try await attempt()
            } catch where Self.isTransient(error) && failures + 1 < tries {
                try await sleep(backoff.isEmpty ? .zero : backoff[min(failures, backoff.count - 1)])
                failures += 1
            }
        }
    }
}
