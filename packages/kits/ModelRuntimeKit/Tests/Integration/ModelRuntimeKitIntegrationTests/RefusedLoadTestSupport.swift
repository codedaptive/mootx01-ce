import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

extension MootAIWireRefusedLoadTests {
    enum RefusedLoadSetup: String, Sendable { case hostedFresh, notHostedOff, notHostedWaiting, loaderWaiting, loaderOff }

    actor LoaderCalls {
        private var counts: [String: Int] = [:]

        func record(_ packageID: String) { counts[packageID, default: 0] += 1 }
        func count(_ packageID: String) -> Int { counts[packageID, default: 0] }
    }

    static func servingHost(calls: LoaderCalls = LoaderCalls()) -> ModelHost {
        ModelHost(loaders: ModelHostLoaders(backends: { descriptor, _ in
            await calls.record(descriptor.packageID)
            return (ServingWireBackend(), HostedPlacement(unit: .neuralEngine))
        }))
    }

    static func refusedLoad(version: UInt32 = 6, operationCount: Int = 1, packageID: String) -> MootAIProtocol.RefusedClassifierLoad {
        MootAIProtocol.RefusedClassifierLoad(protocolVersion: version, requestID: 9, packageID: packageID,
            operationCount: operationCount)
    }

    static func load(_ descriptor: ModelPackageDescriptor) -> MootAIProtocol.Request {
        MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: 1,
                  classifierLoad: .init(descriptor: descriptor, judgeTemplateSHA256: nil))
    }

    static func joinedLoad() async throws
        -> (host: ModelHost, packageID: String, refused: MootAIProtocol.Response, loaded: MootAIProtocol.Response) {
        let (gate, release) = AsyncStream.makeStream(of: Void.self)
        defer { release.finish() }
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            for await _ in gate {}
            return (ServingWireBackend(), HostedPlacement(unit: .neuralEngine))
        }))
        let descriptor = try HostableDescriptor.make()
        let packageID = descriptor.packageID
        let loading = Task { await MootAIWire.answer(load(descriptor), host: host) }
        let listed = await reached { await host.inFlight.keys.contains { $0.model == packageID } }
        try #require(listed)
        let refusing = Task { await MootAIWire.refusedLoadAnswer(refusedLoad(packageID: packageID), host: host) }
        let refused = try #require(await timedResponse(refusing))
        #expect(await host.joinCount(.backend, packageID) == 0)
        #expect(await host.loadStates().first { $0.model == packageID } == nil)
        #expect(await host.inFlight.keys.contains { $0.model == packageID })
        release.finish()
        let loaded = try #require(await timedResponse(loading))
        return (host, packageID, refused, loaded)
    }

    static func timedResponse(_ task: Task<MootAIProtocol.Response, Never>) async -> MootAIProtocol.Response? {
        let (stream, continuation) = AsyncStream<MootAIProtocol.Response?>.makeStream()
        let response = Task { _ = continuation.yield(await task.value) }
        let timeout = Task {
            guard (try? await Task.sleep(for: .seconds(3))) != nil else { return }
            continuation.yield(nil)
        }
        var iterator = stream.makeAsyncIterator()
        let result = await iterator.next() ?? nil
        response.cancel()
        timeout.cancel()
        continuation.finish()
        return result
    }

    static func reached(_ ready: () async -> Bool) async -> Bool {
        let deadline = ContinuousClock.now + .seconds(3)
        while ContinuousClock.now < deadline {
            if await ready() { return true }
            try? await Task.sleep(for: .milliseconds(5))
        }
        return false
    }
}

struct ServingWireBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        RuntimeClassification(requestID: request.requestID, scores: [], coveredLabels: 0, truncated: false)
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.unsupportedPackage }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
