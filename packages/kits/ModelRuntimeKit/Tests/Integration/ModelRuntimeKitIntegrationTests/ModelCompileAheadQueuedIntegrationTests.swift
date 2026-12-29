import Testing
@testable import ModelRuntimeKit

struct ModelCompileAheadQueuedIntegrationTests {
    @Test("a queued compile by model name clears the host's waiting state only under that name",
          arguments: [("nuextract", ModelComputeUnit?.some(.neuralEngine), [ModelLoadState]()),
                      ("other", nil, [.waiting])])
    func queuedCompileByModelNameRechecksHost(_ compiled: String, _ unit: ModelComputeUnit?,
                                              _ states: [ModelLoadState]) async {
        let host = ModelHost(loaders: ModelHostLoaders())
        await host.record("nuextract", failure: ModelCompileAhead.Waiting(model: "nuextract"))
        let queue = ModelCompileAheadQueue()
        host.recheckingAfterCompiles(on: queue)
        await queue.enqueue(model: compiled, unit: .neuralEngine) {
            await ModelCompileAhead.compile(model: compiled, units: [.neuralEngine], announce: { _, _ in }) { _ in }
        }
        await queue.whenIdle()
        #expect(await host.loadStates().map(\.state) == states)
        #expect(await host.unit(for: "nuextract") == unit)
    }
}
