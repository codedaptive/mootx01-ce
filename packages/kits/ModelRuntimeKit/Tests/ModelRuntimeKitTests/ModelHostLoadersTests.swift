import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit

private struct LoaderTestBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.unsupportedPackage }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.unsupportedPackage }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}

private func loaderDescriptor(assets: [ModelAsset] = []) throws -> ModelPackageDescriptor {
    func descriptor(_ id: String) -> ModelPackageDescriptor {
        ModelPackageDescriptor(packageID: id, checkpointRevision: "r", assets: assets, tokenizerHash: "",
            architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v",
            supportedTaskKinds: ["classification"], languages: [], inputLimit: 1, outputLimit: 0,
            installedBytes: assets.reduce(0) { $0 + $1.bytes }, estimatedPeakBytes: 1)
    }
    return descriptor(try descriptor("").derivedPackageID())
}

private func extractionRequest() throws -> MootAIProtocol.Request {
    try MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: 7,
        extraction: MootAIPayload(encoding: ["sourceText": "notes"]))
}

private func operation(_ name: String, serves: Bool) -> MootAIOperation {
    MootAIOperation(name: name, serves: { _ in serves }, unit: { _, _ in .cpu },
        answer: { request, _ in .rawSuccess(requestID: request.requestID, output: name) })
}

@Suite("Model host registrations and wire")
struct ModelHostLoadersTests {
    @Test(arguments: [
        (0, true, true, "catch-all"), (1, true, true, "registered"),
        (1, false, false, nil), (2, true, true, nil)
    ] as [(Int, Bool, Bool, String?)])
    func backendLoader(registrations: Int, matches: Bool, catchAll: Bool, expected: String?) async throws {
        let called = Mutex<String?>(nil)
        let catchAllLoader: ModelHostLoaders.BackendLoader = { _, _ in
            called.withLock { $0 = "catch-all" }; return (LoaderTestBackend(), nil)
        }
        var loaders = ModelHostLoaders(backends: catchAll ? catchAllLoader : nil)
        for index in 0..<registrations {
            loaders.register(ModelBackendRegistration(name: "registration-\(index)", matches: { _ in matches },
                load: { _, _ in called.withLock { $0 = "registered" }; return (LoaderTestBackend(), nil) }))
        }
        let descriptor = try loaderDescriptor()
        let selected = loaders.backendLoader(for: descriptor)
        #expect((selected != nil) == (expected != nil))
        if let selected { _ = try await selected(descriptor, nil) }
        #expect(called.withLock { $0 } == expected)
    }

    @Test(arguments: [1, 2])
    func loadBackend(matches: Int) async throws {
        let called = Mutex(0)
        var loaders = ModelHostLoaders(backends: { _, _ in
            Issue.record("catch-all must not run"); return (LoaderTestBackend(), nil)
        })
        for index in 0..<matches {
            loaders.register(ModelBackendRegistration(name: "registration-\(index)", matches: { _ in true },
                load: { _, _ in called.withLock { $0 += 1 }; return (LoaderTestBackend(), nil) }))
        }
        let descriptor = try loaderDescriptor()
        let host = ModelHost(loaders: loaders)
        if matches == 1 {
            _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
            #expect(called.withLock { $0 } == 1)
        } else {
            await #expect(throws: ModelHostError.notHosted(descriptor.packageID)) {
                _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
            }
            #expect(called.withLock { $0 } == 0)
            #expect(await host.loadStates().first { $0.model == descriptor.packageID }?.state == .off)
        }
    }

    @Test(arguments: [true, false])
    func operationForRequest(served: Bool) throws {
        var loaders = ModelHostLoaders()
        loaders.register(operation("first", serves: served))
        loaders.register(operation("second", serves: served))
        #expect(try loaders.operation(for: extractionRequest())?.name == (served ? "first" : nil))
    }

    @Test(arguments: [true, false])
    func wireAnswer(served: Bool) async throws {
        var loaders = ModelHostLoaders()
        if served { loaders.register(operation("served", serves: true)) }
        let host = ModelHost(loaders: loaders)
        let request = try extractionRequest()
        let answer = await MootAIWire.answer(request, host: host)
        if served {
            #expect(answer.rawOutput == "served")
        } else {
            #expect(answer.errorCode == "modelOff")
            #expect(answer.error == "mootai serves no operation for this request")
            #expect(await MootAIWire.unit(for: request, host: host) == nil)
        }
    }

    @Test(arguments: [true, false])
    func wireBackendLoader(valid: Bool) async throws {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: url) }
        try Data("abc".utf8).write(to: url)
        let digest = valid ? "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
                           : "0000000000000000000000000000000000000000000000000000000000000000"
        let descriptor = try loaderDescriptor(assets: [ModelAsset(name: "weights", path: url.path, sha256: digest, bytes: 3)])
        let called = Mutex(false)
        let loader = MootAIWire.backendLoader { _, _ in
            called.withLock { $0 = true }; return LoaderTestBackend()
        }
        if valid {
            let result = try await loader(descriptor, nil)
            #expect(result.backend is LoaderTestBackend)
            #expect(result.placement == nil)
            #expect(called.withLock { $0 })
        } else {
            await #expect(throws: RuntimeFailure.assetMismatch) { _ = try await loader(descriptor, nil) }
            #expect(!called.withLock { $0 })
        }
    }
}
