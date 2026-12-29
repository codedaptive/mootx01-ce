import Foundation
import Synchronization

public actor ModelCompileAheadQueue {
    public static let shared = ModelCompileAheadQueue()

    public typealias CompiledHook = @Sendable (_ model: String, _ unit: ModelComputeUnit,
                                               _ compiles: [ModelUnitCompile]) async -> Void

    private struct Job {
        let key: String
        let model: String
        let unit: ModelComputeUnit
        let run: @Sendable () async -> [ModelUnitCompile]
    }

    private nonisolated let hooks = Mutex<(next: UInt64, registered: [(id: UInt64, hook: CompiledHook)])>((0, []))
    private var waiting: [Job] = []
    private var running: Job?
    private var callingHooks = false
    private var refused: Set<String> = []
    private var idleWaiters: [CheckedContinuation<Void, Never>] = []

    public init() {}

    public func enqueue(model: String, unit: ModelComputeUnit,
                        _ job: @escaping @Sendable () async -> [ModelUnitCompile]) {
        let key = "\(model)@\(unit.rawValue)"
        guard !refused.contains(key), running?.key != key || callingHooks,
              !waiting.contains(where: { $0.key == key }) else { return }
        waiting.append(Job(key: key, model: model, unit: unit, run: job))
        if running == nil { startNext() }
    }

    @discardableResult
    public nonisolated func onCompiled(_ hook: @escaping CompiledHook) -> UInt64 {
        hooks.withLock { hooks in
            hooks.next += 1
            hooks.registered.append((hooks.next, hook))
            return hooks.next
        }
    }

    public nonisolated func removeOnCompiled(_ id: UInt64) {
        hooks.withLock { $0.registered.removeAll { $0.id == id } }
    }

    public func queued() -> [String] {
        (running.map { [$0.key] } ?? []) + waiting.map(\.key)
    }

    public func holdsJob(for model: String) -> Bool {
        waiting.contains { $0.model == model } || (!callingHooks && running?.model == model)
    }

    public func whenIdle() async {
        guard running != nil else { return }
        await withCheckedContinuation { idleWaiters.append($0) }
    }

    private func startNext() {
        callingHooks = false
        guard !waiting.isEmpty else {
            running = nil
            idleWaiters.forEach { $0.resume() }
            idleWaiters.removeAll()
            return
        }
        let next = waiting.removeFirst()
        running = next
        Task.detached {
            let compiles = await next.run()
            await self.beginHooks(after: next, compiles)
            for hook in self.hooks.withLock({ $0.registered.map(\.hook) }) {
                await hook(next.model, next.unit, compiles)
            }
            await self.startNext()
        }
    }

    private func beginHooks(after job: Job, _ compiles: [ModelUnitCompile]) {
        callingHooks = true
        guard compiles.contains(where: { compile in
            guard compile.model == job.model, compile.unit == job.unit else { return false }
            switch compile.outcome {
            case .failed, .barredByEngineRefusal: return true
            case .compiled, .alreadyCompiled, .nothingToCompile: return false
            }
        }) else { return }
        refused.insert(job.key)
    }
}
