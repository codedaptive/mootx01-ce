// EngineLoadPolicy.swift
//
// Retry and fallback timing of the engine load, and the error classes it
// reads. The policy itself is described in `CoreAIEntrypointModel.swift`.

import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import CorpusKit

/// Retry and fallback timing of the engine load; the clock and the sleep
/// are parameters so the tests run the policy without waiting.
struct EngineLoadPolicy: Sendable {
    /// Tries of one engine re-attempt (`reattempt`), its transient refusals
    /// included.
    let tries: Int
    /// The waits between tries on the engine: the load hands them to
    /// ModelRuntimeKit's same-rung retry (`engineRetryDelays`, one engine try
    /// more than delays), and the re-attempt sleeps them between its `tries`.
    let backoff: [Duration]
    /// The shortest interval between two re-attempts from the fallback.
    let reattemptInterval: Duration
    /// How the policy waits.
    let sleep: @Sendable (Duration) async throws -> Void
    /// The policy's clock.
    let now: @Sendable () -> ContinuousClock.Instant
    /// Start the ladder at the GPU, with no engine attempt and no re-attempt. Off unless the operator
    /// sets MOOTX01_ENCODER_UNIT=gpu: while other processes hold the Neural Engine's program slots the
    /// engine refuses (Code=54), and the GPU load that follows a refused engine attempt asserts in
    /// MPSGraph. The CPU rung still follows a refused GPU.
    var gpuOnly: Bool = false
    /// What an engine refusal does: walk on to the GPU (`.fallBack`), or end
    /// the load with `EncoderError.engineRefused` and load nothing on the GPU
    /// (`.wait`; `ModelProcessPolicy.engineRefusalRule`).
    var refusalRule: ModelProcessPolicy.EngineRefusalRule = .fallBack
    /// Whether the engine has refused a model in this process; under `.wait`
    /// every GPU rung is then refused (`ModelProcessPolicy.engineRefusedInProcess`).
    var refusedInProcess: @Sendable () -> Bool = { false }
    /// Notes an engine refusal under `.wait` for the whole process
    /// (`ModelProcessPolicy.noteEngineRefusal`; tests count the calls).
    var noteRefusal: @Sendable () -> Void = {}
    var cacheRoot: URL = CoreAICompiledCache.defaultRoot

    /// Three engine tries over two seconds (0.5 s, then 1.5 s) in a load and
    /// in a re-attempt; re-attempts at most
    /// once a minute; GPU only when MOOTX01_ENCODER_UNIT=gpu; the process's
    /// engine refusal rule. Read at each load, so a rule the process set
    /// before its first load holds.
    static var live: EngineLoadPolicy {
        EngineLoadPolicy(
            tries: 3, backoff: [.milliseconds(500), .milliseconds(1500)], reattemptInterval: .seconds(60),
            sleep: { try await Task.sleep(for: $0) }, now: { ContinuousClock.now },
            gpuOnly: ProcessInfo.processInfo.environment["MOOTX01_ENCODER_UNIT"] == "gpu",
            refusalRule: ModelProcessPolicy.engineRefusalRule,
            refusedInProcess: { ModelProcessPolicy.engineRefusedInProcess },
            noteRefusal: { ModelProcessPolicy.noteEngineRefusal() })
    }

    /// Whether Core AI marks `error` transient. Matches the word, not the
    /// whole Code=54 text, so any error Core AI calls transient is retried;
    /// an overrun or a dead model never is, by its case.
    static func isTransient(_ error: any Error) -> Bool {
        guard !isDeadOrOverrun(error) else { return false }
        return String(describing: error).localizedCaseInsensitiveContains("transient")
            || (error as NSError).localizedDescription.localizedCaseInsensitiveContains("transient")
    }

    /// Whether the engine refused: a compile the engine guard refused
    /// (`EncoderError.engineRefused`), or what the process policy calls a
    /// refusal (`ModelProcessPolicy.isEngineRefusal`). An overrun or a dead
    /// model never is, by its case, whatever its text says.
    static func isRefusal(_ error: any Error) -> Bool {
        guard !isDeadOrOverrun(error) else { return false }
        if let encoderError = error as? EncoderError, case .engineRefused = encoderError { return true }
        return ModelProcessPolicy.isEngineRefusal(error)
    }

    /// The first line of `error`'s description: the fallback reason the
    /// status prints.
    static func reason(_ error: any Error) -> String {
        String(String(describing: error).split(separator: "\n", maxSplits: 1).first ?? "")
    }

    /// Whether a model that requested `requested` and is at `placement`
    /// should load on the engine again now: only when it asked for the
    /// engine, is off it, `gpuOnly` is off, and the last re-attempt (`last`)
    /// is at least `reattemptInterval` before `now`.
    func reattemptDue(requested: ComputePlacement.Unit, placement: ComputePlacement,
                      last: ContinuousClock.Instant?, now: ContinuousClock.Instant) -> Bool {
        guard requested == .neuralEngine, !gpuOnly, placement.unit != .neuralEngine else { return false }
        if let last, now - last < reattemptInterval { return false }
        return true
    }
}
