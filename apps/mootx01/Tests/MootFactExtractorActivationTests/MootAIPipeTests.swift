#if os(macOS) && canImport(CoreAI) && canImport(MootAIProgram)
import Foundation
@testable import ModelRuntimeKit
import Testing
@testable import MootAIProgram

/// `mootai`'s pipe loop over pipes, nothing hosted: every frame is answered
/// whole, with slots and load states, and the loop ends when stdin closes.
@Suite("mootai pipe loop", .serialized)
struct MootAIPipeTests {
    private typealias P = MootAIProtocol

    @Test("health, a refused version, a model not hosted and two operations, each answered")
    func thePipeLoopAnswersEveryFrame() async throws {
        let (toLoop, fromLoop) = (Pipe(), Pipe())
        let host = ModelHost(loaders: ModelHostLoaders())
        let serving = Task {
            try await MootAICommand.serve(host: host, input: toLoop.fileHandleForReading,
                                          output: fromLoop.fileHandleForWriting)
        }
        let requests = [
            P.Request(protocolVersion: P.version, requestID: 1, health: .init()),
            P.Request(protocolVersion: 5, requestID: 2, health: .init()),
            P.Request(protocolVersion: P.version, requestID: 3,
                      encode: .init(model: "arctic-embed-s-w60", textKind: .span, texts: ["a"])),
            P.Request(protocolVersion: P.version, requestID: 4, score: .init(model: "m", query: "q", passages: []),
                      health: .init()),
        ]
        var answers: [UInt64: P.Response] = [:]
        for request in requests {
            try P.write(request, to: toLoop.fileHandleForWriting)
            let answer = try #require(try P.read(P.Response.self, from: fromLoop.fileHandleForReading))
            answers[answer.requestID] = answer
        }
        try toLoop.fileHandleForWriting.close()
        try await serving.value
        #expect(answers.count == 4 && answers.values.allSatisfy { $0.slots != nil && $0.loadState != nil })
        #expect(answers[1]?.error == nil)
        #expect(answers[2]?.error == "unsupported mootai protocol 5")
        #expect(answers[3]?.errorCode == "modelOff")
        #expect(answers[4]?.error == "mootai request must select exactly one operation")
    }

    @Test("the serve host loads the FDC lattice classifier through its registration and has no catch-all loader",
          arguments: [("fdc-lattice-gliclass-fgz-coreai", ["fdc-lattice-gliclass-fgz-coreai"]), ("gliclass-coreai", [])])
    func theServeHostRegistersTheLatticeClassifier(architecture: String, registrations: [String]) throws {
        let (rule, gpuFirst) = (ModelProcessPolicy.engineRefusalRule, ModelProcessPolicy.gpuFirstModels)
        defer { (ModelProcessPolicy.engineRefusalRule, ModelProcessPolicy.gpuFirstModels) = (rule, gpuFirst) }
        let host = try MootAICommand.Hosting.parse([]).host(extractor: nil)
        let descriptor = ModelPackageDescriptor(packageID: "p", checkpointRevision: "v1", assets: [], tokenizerHash: "",
            architecture: architecture, precision: "fp32", backendABI: "coreai-gliclass-v1", adapterVersion: "1",
            supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 64 * 1024, outputLimit: 0,
            installedBytes: 0, estimatedPeakBytes: 0)
        #expect(host.loaders.backendRegistrations.filter { $0.matches(descriptor) }.map(\.name) == registrations)
        #expect(host.loaders.backends == nil)
    }

    @Test("the serve host clears a compile-ahead wait when a compile lands on its queue")
    func theServeHostClearsAWaitWhenACompileLands() async throws {
        let (rule, gpuFirst, startUnit) = (ModelProcessPolicy.engineRefusalRule, ModelProcessPolicy.gpuFirstModels,
                                           ModelProcessPolicy.startUnit)
        defer {
            (ModelProcessPolicy.engineRefusalRule, ModelProcessPolicy.gpuFirstModels) = (rule, gpuFirst)
            ModelProcessPolicy.startUnit = startUnit
        }
        let queue = ModelCompileAheadQueue()
        let host = try MootAICommand.Hosting.parse([]).host(extractor: nil, queue: queue)
        await host.record("compile-model", failure: ModelCompileAhead.Waiting(model: "compile-model"))
        #expect(await host.loadStates().map(\.state) == [.waiting])
        await queue.enqueue(model: "compile-model", unit: .neuralEngine) {
            [ModelUnitCompile(model: "compile-model", unit: .neuralEngine, outcome: .compiled)]
        }
        await queue.whenIdle()
        #expect(await host.loadStates().isEmpty)
        #expect(await host.unit(for: "compile-model") == .neuralEngine)
        #expect(try await host.hostedModel("compile-model") { 42 } == 42)
    }
}
#endif
