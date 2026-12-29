#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("Compile ahead through the model host", .processQuiet(.shared))
struct ModelCompileAheadIntegrationTests: MootAIChildFixtures {
    @Test("install compile is reused by the host")
    func installCompileIsReusedByTheHost() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = try proxyDescriptor(in: root)
        let queue = ModelCompileAheadQueue()
        let loaders = compileAheadLoaders(root: root, queue: queue)
        let first = await ModelCompileAhead.compile(descriptor, loaders: loaders, units: [.neuralEngine], announce: { _, _ in })
        #expect(first == [ModelUnitCompile(model: descriptor.packageID, unit: .neuralEngine, outcome: .compiled)])
        #expect(FileManager.default.fileExists(atPath: root.appendingPathComponent("neural-engine").path))
        let second = await ModelCompileAhead.compile(descriptor, loaders: loaders, units: [.neuralEngine], announce: { _, _ in })
        #expect(second == [ModelUnitCompile(model: descriptor.packageID, unit: .neuralEngine, outcome: .alreadyCompiled)])
        let host = ModelHost(loaders: loaders)
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
        let status = try #require(await host.loadStates().first)
        #expect(status.unit == .neuralEngine)
        #expect(status.reason == nil)
        await queue.whenIdle()
    }

    @Test("a lower host load queues compilation for a fresh host")
    func lowerLoadQueuesCompilationForFreshHost() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = try proxyDescriptor(in: root)
        let queue = ModelCompileAheadQueue()
        let loaders = compileAheadLoaders(root: root, queue: queue)
        let host = ModelHost(loaders: loaders)
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
        let lower = try #require(await host.loadStates().first)
        #expect(lower.unit == .gpu)
        #expect(lower.reason == "neural-engine: compiled entry missing; compiling ahead")
        await queue.whenIdle()
        #expect(FileManager.default.fileExists(atPath: root.appendingPathComponent("neural-engine").path))
        let fresh = ModelHost(loaders: loaders)
        _ = try await fresh.loadBackend(descriptor, judgeTemplateSHA256: nil)
        let resumed = try #require(await fresh.loadStates().first)
        #expect(resumed.unit == .neuralEngine)
        #expect(resumed.reason == nil)
        await queue.whenIdle()
    }

    @Test("an encoder's lower load queues a compile by model id for a fresh host")
    func encoderLowerLoadQueuesCompileByModelIDForFreshHost() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        let queue = ModelCompileAheadQueue()
        let loader = MootAIWire.spanEncoderLoader(queue: queue) { model, preferred in
            let result = try await ModelComputeLadder.load(model: model, preferring: preferred, entry: { unit in
                guard unit == .neuralEngine else { return .none }
                return FileManager.default.fileExists(atPath: root.appendingPathComponent(unit.rawValue).path) ? .inPlace : .missing
            }) { unit in
                try FileManager.default.createDirectory(at: root.appendingPathComponent(unit.rawValue), withIntermediateDirectories: true)
            }
            return CompileAheadEncoder(placement: HostedPlacement(unit: result.placement.unit, fallbackReason: result.placement.fallbackReason))
        }
        let loaders = ModelHostLoaders(spanEncoders: ["encoder": loader])
        let host = ModelHost(loaders: loaders)
        _ = try await host.encode(model: "encoder", kind: .span, texts: ["text"])
        let lower = try #require(await host.loadStates().first)
        #expect(lower.unit == .gpu)
        #expect(lower.reason == "neural-engine: compiled entry missing; compiling ahead")
        await queue.whenIdle()
        #expect(FileManager.default.fileExists(atPath: root.appendingPathComponent("neural-engine").path))
        let fresh = ModelHost(loaders: loaders)
        _ = try await fresh.encode(model: "encoder", kind: .span, texts: ["text"])
        let resumed = try #require(await fresh.loadStates().first)
        #expect(resumed.unit == .neuralEngine)
        #expect(resumed.reason == nil)
        let compiled = await ModelCompileAhead.compile(model: "encoder", loaders: loaders, units: [.neuralEngine], announce: { _, _ in })
        #expect(compiled == [ModelUnitCompile(model: "encoder", unit: .neuralEngine, outcome: .alreadyCompiled)])
        await queue.whenIdle()
    }

    @Test("move-up waits for the model's last queued compile")
    func moveUpWaitsForQueue() async {
        let queue = ModelCompileAheadQueue()
        let host = ModelHost(loaders: ModelHostLoaders())
        host.recheckingAfterCompiles(on: queue)
        await host.record("queue-model", placement: HostedPlacement(unit: .gpu, fallbackReason: "lower"))
        let release = AsyncStream.makeStream(of: Void.self)
        await queue.enqueue(model: "queue-model", unit: .neuralEngine) {
            for await _ in release.stream { break }
            return [ModelUnitCompile(model: "queue-model", unit: .neuralEngine, outcome: .compiled)]
        }
        await queue.enqueue(model: "queue-model", unit: .cpu) {
            #expect(await host.loadStates() == [ModelLoadStatus(model: "queue-model", state: .runningLower,
                                                               unit: .gpu, reason: "lower")])
            #expect(await host.loadStates().first?.moveUpUnit == nil)
            return [ModelUnitCompile(model: "queue-model", unit: .cpu, outcome: .failed("compile failed"))]
        }
        release.continuation.yield()
        release.continuation.finish()
        await queue.whenIdle()
        #expect(await host.loadStates() == [ModelLoadStatus(model: "queue-model", state: .runningLower, unit: .gpu,
            reason: "compiled entry in place on neural-engine; moving up between requests")])
        #expect(await host.loadStates().first?.moveUpUnit == .neuralEngine)
    }

    @Test("initializing a host does not subscribe it to the shared compile queue")
    func initDoesNotSubscribeToSharedQueue() async {
        let model = "unsubscribed-\(UUID().uuidString)"
        let host = ModelHost(loaders: ModelHostLoaders())
        await host.record(model, failure: ModelCompileAhead.Waiting(model: model))
        await ModelCompileAheadQueue.shared.enqueue(model: model, unit: .neuralEngine) {
            [ModelUnitCompile(model: model, unit: .neuralEngine, outcome: .compiled)]
        }
        await ModelCompileAheadQueue.shared.whenIdle()
        #expect(await host.loadStates() == [ModelLoadStatus(model: model, state: .waiting,
                                                           reason: "compiled entry missing; compiling ahead")])
        host.recheckingAfterCompiles(on: .shared)
        await ModelCompileAheadQueue.shared.enqueue(model: model, unit: .neuralEngine) {
            [ModelUnitCompile(model: model, unit: .neuralEngine, outcome: .compiled)]
        }
        await ModelCompileAheadQueue.shared.whenIdle()
        #expect(await host.loadStates().isEmpty)
    }

    @Test("a model whose every unit waits on compile-ahead is recorded waiting")
    func modelWhoseEveryUnitWaitsOnCompileAheadIsRecordedWaiting() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        let queue = ModelCompileAheadQueue()
        let release = AsyncStream.makeStream(of: Void.self)
        await queue.enqueue(model: "hold", unit: .cpu) {
            for await _ in release.stream { break }
            return []
        }
        let loader = MootAIWire.pairScorerLoader(queue: queue) { model, preferred in
            let result = try await ModelComputeLadder.load(model: model, preferring: preferred, entry: { unit in
                FileManager.default.fileExists(atPath: root.appendingPathComponent(unit.rawValue).path) ? .inPlace : .missing
            }) { unit in
                try FileManager.default.createDirectory(at: root.appendingPathComponent(unit.rawValue), withIntermediateDirectories: true)
            }
            return CompileAheadScorer(placement: HostedPlacement(unit: result.placement.unit, fallbackReason: result.placement.fallbackReason))
        }
        let host = ModelHost(loaders: ModelHostLoaders(pairScorers: ["scorer": loader]))
        host.recheckingAfterCompiles(on: queue)
        do {
            _ = try await host.score(model: "scorer", query: "q", passages: ["p"])
            Issue.record("Expected a compile-ahead waiting error")
        } catch is ModelCompileAhead.Waiting {
        }
        let status = try #require(await host.loadStates().first)
        #expect(status.state == .waiting)
        #expect(status.reason == "compiled entry missing; compiling ahead")
        release.continuation.yield()
        release.continuation.finish()
        await queue.whenIdle()
        #expect(FileManager.default.fileExists(atPath: root.appendingPathComponent("neural-engine").path))
        #expect(await host.loadStates().isEmpty)
        #expect(try await host.score(model: "scorer", query: "q", passages: ["p"]) == [1])
        #expect(await host.loadStates() == [ModelLoadStatus(model: "scorer", state: .running, unit: .neuralEngine)])
    }
}

private struct CompileAheadEncoder: HostedSpanEncoder {
    let placement: HostedPlacement
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]] { texts.map { _ in [1] } }
    func hostedPlacement() async -> HostedPlacement? { placement }
}

private struct CompileAheadScorer: HostedPairScorer {
    let placement: HostedPlacement
    func score(query: String, passages: [String]) async throws -> [Float] { passages.map { _ in 1 } }
    func hostedPlacement() async -> HostedPlacement? { placement }
}

private func compileAheadLoaders(root: URL, queue: ModelCompileAheadQueue) -> ModelHostLoaders {
    let loader = MootAIWire.backendLoader(queue: queue) { descriptor, _ in
        let result = try await ModelComputeLadder.load(model: descriptor.packageID, preferring: .neuralEngine,
            entry: { unit in
                guard unit == .neuralEngine else { return .none }
                return FileManager.default.fileExists(atPath: root.appendingPathComponent(unit.rawValue).path) ? .inPlace : .missing
            }) { unit in
                try FileManager.default.createDirectory(at: root.appendingPathComponent(unit.rawValue), withIntermediateDirectories: true)
                return CompileAheadBackend()
            }
        return result.value
    }
    return ModelHostLoaders(backends: loader)
}

private struct CompileAheadBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.inferenceFailed }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.inferenceFailed }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
#endif
