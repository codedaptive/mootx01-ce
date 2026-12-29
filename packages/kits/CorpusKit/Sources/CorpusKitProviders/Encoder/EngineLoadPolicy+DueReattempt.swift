// EngineLoadPolicy+DueReattempt.swift
//
// One due re-attempt of a model on a fallback, under its gate: the checks
// before the re-attempt, the re-attempt itself, and the dead check after it.
// `CoreAIEntrypointActor.reattemptEngine` runs it and installs its outcome.

import CorpusKit

extension EngineLoadPolicy {
    func dueReattempt<T: Sendable>(
        requested: ComputePlacement.Unit, placement: ComputePlacement, last: ContinuousClock.Instant?,
        gate: CoreAICallGate, started: (ContinuousClock.Instant) -> Void,
        isolation: isolated (any Actor)? = #isolation,
        _ load: @escaping @Sendable (ComputePlacement.Unit) async throws -> T
    ) async -> EngineReattemptOutcome<T>? {
        let now = self.now()
        guard gate.deadReason == nil,
              reattemptDue(requested: requested, placement: placement, last: last, now: now) else {
            return nil
        }
        started(now)
        let outcome = await reattempt(from: placement, deadReason: { gate.deadReason }, isolation: isolation) { unit in
            try await CoreAICallGate.offPool { try await load(unit) }
        }
        return gate.deadReason == nil ? outcome : nil
    }
}
