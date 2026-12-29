import Foundation
import Synchronization
import Testing
import ModelRuntimeKit

struct LoadAtUseRow: Sendable, CustomTestStringConvertible {
    var name: String
    var entries: [ModelComputeUnit: ModelCompiledEntry]
    var result: String
    var queued: [String]
    var compiled: [String]
    var testDescription: String { name }
}

private let loadAtUseRows: [LoadAtUseRow] = [
    .init(name: "a missing engine entry: lands on the GPU, one job queued under the model name for the engine",
          entries: [.neuralEngine: .missing, .gpu: .inPlace],
          result: "gpu", queued: ["tiny@neural-engine"], compiled: ["tiny@neural-engine"]),
    .init(name: "every entry in place: lands on the engine, nothing queued",
          entries: [.neuralEngine: .inPlace, .gpu: .inPlace],
          result: "neural-engine", queued: [], compiled: []),
    .init(name: "every entry missing: the load still throws waiting, and each unit is queued",
          entries: [.neuralEngine: .missing, .gpu: .missing, .cpu: .missing],
          result: "waiting tiny: compiled entry missing; compiling ahead",
          queued: ["tiny@neural-engine", "tiny@gpu", "tiny@cpu"], compiled: ["tiny@neural-engine", "tiny@gpu", "tiny@cpu"]),
]

@Test("a load at use queues the units its walk found missing, under the model name, with the caller's compile",
      arguments: loadAtUseRows)
func aLoadAtUseQueuesTheMissingUnits(_ row: LoadAtUseRow) async {
    let queue = ModelCompileAheadQueue()
    let queued = Mutex<[String]>([]), compiled = Mutex<[String]>([])
    let hook = queue.onCompiled { model, unit, _ in queued.withLock { $0.append("\(model)@\(unit.rawValue)") } }
    let result: String
    do {
        result = try await ModelCompileAhead.loadAtUse(model: "tiny", queue: queue, {
            try await ModelComputeLadder.load(model: "tiny", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                              entry: { row.entries[$0] ?? .none }) { $0.rawValue }.value
        }) { model, unit in
            compiled.withLock { $0.append("\(model)@\(unit.rawValue)") }
            return [ModelUnitCompile(model: model, unit: unit, outcome: .compiled)]
        }
    } catch let waiting as ModelCompileAhead.Waiting {
        result = "waiting \(waiting.model): \(waiting.reason)"
    } catch {
        result = "\(error)"
    }
    await queue.whenIdle()
    queue.removeOnCompiled(hook)
    #expect(result == row.result)
    #expect(queued.withLock { $0 } == row.queued)
    #expect(compiled.withLock { $0 } == row.compiled)
}

@Test("a load at use queues a failed or refused unit once and a compiled unit on every miss", arguments: [
    (ModelUnitCompile.Outcome.failed("compile failed"), 1),
    (.barredByEngineRefusal, 1),
    (.compiled, 50),
])
func aLoadAtUseQueuesAFailedOrRefusedUnitOnceAndACompiledUnitOnEveryMiss(outcome: ModelUnitCompile.Outcome, expected: Int) async throws {
    let queue = ModelCompileAheadQueue()
    let count = Mutex(0)
    for _ in 0..<50 {
        _ = try await ModelCompileAhead.loadAtUse(model: "tiny", queue: queue, {
            try await ModelComputeLadder.load(model: "tiny", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                              entry: { $0 == .neuralEngine ? .missing : .inPlace }) { $0.rawValue }.value
        }) { model, unit in
            count.withLock { $0 += 1 }
            return [ModelUnitCompile(model: model, unit: unit, outcome: outcome)]
        }
        await queue.whenIdle()
    }
    #expect(count.withLock { $0 } == expected)
}
