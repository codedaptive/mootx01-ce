// CoreAIEntrypointActor.swift
//
// The actor that holds a loaded Core AI encoder model, its placement and the
// functions looked up so far, and re-attempts the engine from a fallback.

import Dispatch
import OSLog
import CorpusKit
import MootProductIdentity

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit")

/// A Core AI encoder asset with an entrypoint per shape of its ladder, its
/// placement, and the functions looked up so far. Generic over the model and
/// function it stores so the re-attempt and its install can be tested with
/// stand-ins; production is `CoreAIEntrypointModel`.
actor CoreAIEntrypointActor<Model: Sendable, Function: Sendable> {
    /// The actor's own serial queue, created with no target, so it targets the overcommit root queue
    /// (`CoreAITimerExecutor` cites libdispatch), which starts a thread past the constrained limit that stuck
    /// Core AI calls use up. Not the default executor: the gate's calls hand their results back to the actor
    /// (`CoreAICallGate`'s entry points run on their caller's executor), and on the cooperative pool that
    /// hand-back would wait for a pool thread to free while every one is held.
    private let queue = DispatchSerialQueue(label: "CorpusKit.CoreAIEntrypoint")
    nonisolated var unownedExecutor: UnownedSerialExecutor { queue.asUnownedSerialExecutor() }

    /// One load: the model, its shape ladder, and the smallest shape's function.
    typealias Loaded = (model: Model, ladder: ShapeLadder, probe: Function)

    /// One input's values, in the scalar type the export fixes for it.
    enum InputValues: Sendable {
        /// Token and segment ids, row-major `[rows, length]`.
        case int16([Int16])
        /// An fp16 `[rows, length]` input, row-major: the attention mask (1
        /// real, 0 pad), or one of the cross encoder's fp16 id inputs.
        case float16([Float16])
        /// An fp16 array of any rank, row-major, in the shape the entrypoint
        /// declares for it: one model's output passed to the next (the cross
        /// encoder's `embeddings`, `[rows, 384, 1, length]`).
        case float16Tensor([Float16], shape: [Int])
    }

    let modelID: String
    let inputNames: [String]
    let outputName: String
    private let policy: EngineLoadPolicy
    /// The unit the caller asked for.
    private let requestedUnit: ComputePlacement.Unit
    /// The shapes the asset carries, read at load from its function names
    /// that carry its prefix; it names each shape's function.
    let ladder: ShapeLadder
    /// The loaded model; readable for tests (`private(set)` is the test seam).
    private(set) var model: Model
    private var placement: ComputePlacement
    /// The functions looked up so far, by entrypoint name; `function(named:)`
    /// adds each lookup, and tests read it.
    var functions: [String: Function]
    /// Bumped each time a re-attempt replaces `model`, so a lookup that
    /// awaited across the replacement is not kept for the new model; readable
    /// for tests.
    private(set) var generation = 0
    private var lastReattempt: ContinuousClock.Instant?
    /// The bounds of this model's Core AI calls and its dead mark.
    let gate: CoreAICallGate
    /// One load attempt on a unit; a re-attempt loads through it.
    private let open: @Sendable (ComputePlacement.Unit) async throws -> Loaded

    /// A model already loaded (`loaded`, at `placement`) for a caller that
    /// requested `requestedUnit`; a fallback placement is logged as a fault.
    init(modelID: String, inputNames: [String], outputName: String, requestedUnit: ComputePlacement.Unit,
         policy: EngineLoadPolicy, gate: CoreAICallGate, loaded: Loaded, placement: ComputePlacement,
         open: @escaping @Sendable (ComputePlacement.Unit) async throws -> Loaded) {
        self.gate = gate
        self.modelID = modelID
        self.inputNames = inputNames
        self.outputName = outputName
        self.policy = policy
        self.requestedUnit = requestedUnit
        self.ladder = loaded.ladder
        self.model = loaded.model
        self.placement = placement
        self.functions = [loaded.ladder.entrypointName(for: loaded.ladder.smallest): loaded.probe]
        self.open = open
        if placement.fallbackReason != nil {
            log.fault(
                "encoder: \(modelID, privacy: .public) requested \(requestedUnit.rawValue, privacy: .public), loaded on \(placement.description, privacy: .public)")
        }
    }

    /// Where the model was loaded to run.
    func computePlacement() -> ComputePlacement { placement }

    func reattemptEngine() async {
        guard let outcome = await policy.dueReattempt(
            requested: requestedUnit, placement: placement, last: lastReattempt, gate: gate,
            started: { lastReattempt = $0 }, open
        ) else { return }
        switch outcome {
        case .moved(let loaded, let moved):
            model = loaded.model
            generation += 1
            functions = [loaded.ladder.entrypointName(for: loaded.ladder.smallest): loaded.probe]
            placement = moved
            log.notice("encoder: \(self.modelID, privacy: .public) back on the neural-engine")
        case .stayed(let stayed):
            placement = stayed
            log.fault(
                "encoder: \(self.modelID, privacy: .public) stays on the fallback: \(self.placement.description, privacy: .public)")
        }
    }
}
