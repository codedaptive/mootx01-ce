import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Test("a hosted model refusal leaves a same-key backend loaded", arguments: ["encode", "score"])
func aHostedModelRefusalLeavesASameKeyBackendLoaded(_ operation: String) async throws {
    let descriptor = try validDescriptor()
    let packageID = descriptor.packageID
    let backend = RefusingRunBackend(packageID: packageID)
    let host = ModelHost(loaders: ModelHostLoaders(
        spanEncoders: [packageID: { _, _ in RefusingSpanEncoder() }],
        pairScorers: [packageID: { _, _ in RefusingPairScorer() }],
        backends: { _, _ in (backend, HostedPlacement(unit: .neuralEngine)) }))
    _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
    switch operation {
    case "encode":
        await #expect(throws: ModelEngineRefusal.self) { _ = try await host.encode(model: packageID, kind: .span, texts: ["x"]) }
    case "score":
        await #expect(throws: ModelEngineRefusal.self) { _ = try await host.score(model: packageID, query: "x", passages: ["y"]) }
    default: Issue.record("unexpected operation \(operation)")
    }
    #expect(await host.backend(packageID) != nil)
    #expect(await backend.unloadCalls() == 0)
}

@Test("a refusal from a replaced backend leaves the replacement loaded")
func aRefusalFromAReplacedBackendLeavesTheReplacementLoaded() async throws {
    let descriptor = try validDescriptor()
    let packageID = descriptor.packageID
    let gate = RefusalGate()
    let first = RefusingRunBackend(packageID: packageID, classifyGate: gate)
    let replacement = RefusingRunBackend(packageID: packageID)
    let sequence = RefusalBackendSequence(first: first, second: replacement)
    let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
        (await sequence.next(), HostedPlacement(unit: .neuralEngine))
    }))
    _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
    let run = Task { try await host.classify(packageID: packageID, refusalClassification()) }
    let entered = await waitForRefusalState { await gate.didEnter() }
    #expect(entered, "first backend did not enter classify")
    await host.unloadBackend(packageID)
    _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
    await gate.open()
    await #expect(throws: ModelEngineRefusal.self) { _ = try await run.value }
    #expect(await host.backend(packageID) != nil)
    #expect(await replacement.unloadCalls() == 0)
    #expect(await host.loadStates().first { $0.model == packageID }?.state != .waiting)
}
