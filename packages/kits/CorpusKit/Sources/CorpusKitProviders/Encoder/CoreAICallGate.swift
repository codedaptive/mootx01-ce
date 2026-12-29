// CoreAICallGate.swift
//
// The entry points are `nonisolated(nonsending)` and the wait runs under a
// task-executor preference for a serial Dispatch queue of its own, so the
// result reaches an actor caller with every cooperative-pool thread held
// (CoreAICallGatePoolHeldTests). After the wait the caller continues on its
// caller's executor (the pool for a nonisolated caller, such as the first load).
//

import Dispatch
import OSLog
import Synchronization
import CorpusKit
import MootProductIdentity

final class CoreAICallGate: Sendable {
    private let modelID: String
    private let bounds: CoreAICallBounds
    private let dead = Mutex<String?>(nil)

    /// Runs the Core AI calls and the lookups (SE-0417), never the timers. The default, one shared executor on a
    /// concurrent Dispatch queue, is the only one the product uses: a load holds a thread through its synchronous
    /// steps and a stuck call holds one for good, which must never be a pool thread. A test binds its own
    /// (`CoreAICallGate.$executor.withValue`) to stand in for it.
    @TaskLocal static var executor: any TaskExecutor =
        DispatchTaskExecutor(DispatchQueue(label: "CorpusKit.CoreAICall", attributes: .concurrent))
    /// Runs the overrun timers. The default, `CoreAITimerExecutor.shared`, is the only one the product uses; a test
    /// binds a stand-in (`CoreAICallGate.$timerExecutor.withValue`).
    @TaskLocal static var timerExecutor: any TaskExecutor = CoreAITimerExecutor.shared
    /// The task-executor preference each wait runs under, so its result reaches an actor caller with every pool
    /// thread held (CoreAICallGatePoolHeldTests). A serial queue with no target targets the overcommit root queue
    /// (`CoreAITimerExecutor` cites libdispatch), which starts a thread past the constrained limit that stuck Core
    /// AI calls use up.
    static let waitExecutor = DispatchTaskExecutor(DispatchQueue(label: "CorpusKit.CoreAICallWait"))
    private static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit")

    init(modelID: String, bounds: CoreAICallBounds) {
        self.modelID = modelID
        self.bounds = bounds
    }

    /// nil while the model is live; the cause once it is dead.
    var deadReason: String? { dead.withLock { $0 } }

    /// A prediction: `.modelDead` at once when dead; `op`'s error, a `CancellationError` included (the model is
    /// then dead), is rethrown unchanged this once; the caller's own cancellation throws `CancellationError` and
    /// marks nothing; an overrun of `bounds.run` marks the model dead and throws `.deadlineExceeded`.
    nonisolated(nonsending) func run<T: Sendable>(_ step: String, _ op: @escaping @Sendable () async throws -> T)
        async throws -> T {
        try requireLive()
        let outcome = await Self.decide(bound: bounds.run, sleep: bounds.sleep, op)
        if case .ended(.failure(let error)) = outcome { markDead(since: "\(step) threw an error", error: error) }
        return try outcome.get(modelID, step, bounds.run) { markDead(since: $0, error: nil) }
    }

    nonisolated(nonsending) func lookup<T: Sendable>(_ op: @escaping @Sendable () throws -> T)
        async throws -> T {
        try requireLive()
        return try await Self.offPool(op)
    }

    nonisolated(nonsending) static func offPool<T: Sendable>(_ op: @escaping @Sendable () async throws -> T)
        async throws -> T {
        try await decide(op).get()
    }

    private func requireLive() throws {
        if let dead = deadReason { throw EncoderError.modelDead(dead) }
    }

    /// Marks the model dead once. The dead text names only the cause; a runtime error's own text is logged here
    /// and never put in it, so the dead error cannot read as an engine refusal.
    private func markDead(since cause: String, error: (any Error)?) {
        let reason = "\(modelID): dead since \(cause)"
        let first = dead.withLock { dead -> Bool in
            guard dead == nil else { return false }
            dead = reason
            return true
        }
        guard first else { return }
        Self.log.fault("encoder: \(reason, privacy: .public)\(error.map { ": \($0)" } ?? "", privacy: .public)")
    }
}
