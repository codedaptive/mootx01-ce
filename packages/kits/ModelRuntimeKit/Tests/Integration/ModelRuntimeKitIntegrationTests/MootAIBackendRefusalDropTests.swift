#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("MootAI backend refusal through the manager", .processQuiet(.shared))
struct MootAIBackendRefusalDropTests: MootAIChildFixtures {
    @Test("a proxy waiting refusal drops the backend", arguments: ["classify", "generate"])
    func aProxyWaitingRefusalIsDropped(_ operation: String) async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = try proxyDescriptor(in: root)
        var refusal = MootAIProtocol.Response.failure(requestID: 2, error: "the Neural Engine refused p", errorCode: "waiting")
        refusal.runtimeFailure = "resourceDenied"
        var generation = MootAIProtocol.Response(protocolVersion: MootAIProtocol.version, requestID: 3,
                                                  result: nil, rawOutput: nil, error: nil)
        generation.generation = .init(text: "ok", stopReason: "done", inputTokens: 1, outputTokens: 1)
        try frames([ack(1, descriptor.packageID)], in: root, "load.bin")
        try frames([ack(3, descriptor.packageID)], in: root, "reload.bin")
        try frames([refusal], in: root, "refusal.bin")
        try frames([operation == "classify" ? classified(3) : generation], in: root, "second.bin")
        // After a drop the child exits. The next launch acknowledges request 3;
        // a child that stayed would answer request 3 from second.bin, without hanging.
        let mootai = try child(#"if [ -e "$0/started" ]; then next; /bin/cat "$0/reload.bin"; exec /bin/cat > /dev/null; fi; "#
            + #"/usr/bin/touch "$0/started"; next; /bin/cat "$0/load.bin"; next; /bin/cat "$0/refusal.bin"; "#
            + #"next; /bin/cat "$0/second.bin"; exec /bin/cat > /dev/null"#, in: root)
        let factory = ProxyFactory(child: mootai)
        let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .worker, factory: factory)
        try await manager.register(descriptor: descriptor)
        let lease = try await manager.reserve(request: proxyReservation(descriptor.packageID))
        let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
        if operation == "classify" {
            let input = request()
            await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await manager.classify(request: input, session: session) }
            await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await manager.classify(request: input, session: session) }
        } else {
            let input = StructuredGenerationRequest(requestID: UUID(), renderedInput: Data("x".utf8),
                maximumOutputTokens: 1, deadline: Date(timeIntervalSinceNow: 60))
            await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await manager.generate(request: input, session: session) }
            await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await manager.generate(request: input, session: session) }
        }
        #expect(await factory.unloadCount() == 1)
        #expect(!(await manager.status(now: Date()).loadedPackages.contains(descriptor.packageID)))
        #expect(await manager.capabilities().contains { $0.packageID == descriptor.packageID })
        _ = try await manager.session(packageID: descriptor.packageID, reservation: lease)
        #expect(await factory.loadCount() == 2)
        await manager.release(reservation: lease)
        _ = await manager.unloadIfIdle(packageID: descriptor.packageID)
    }

    @Test("a proxy resource denial without an error code drops nothing")
    func aProxyResourceDeniedWithoutErrorCodeDropsNothing() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = try proxyDescriptor(in: root)
        var denial = MootAIProtocol.Response.failure(requestID: 2, error: "admission denied", errorCode: nil)
        denial.runtimeFailure = "resourceDenied"
        try frames([ack(1, descriptor.packageID)], in: root, "load.bin")
        try frames([denial], in: root, "denial.bin")
        try frames([classified(3)], in: root, "answer.bin")
        let mootai = try child(#"next; /bin/cat "$0/load.bin"; next; /bin/cat "$0/denial.bin"; "#
            + #"next; /bin/cat "$0/answer.bin"; exec /bin/cat > /dev/null"#, in: root)
        let factory = ProxyFactory(child: mootai)
        let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .worker, factory: factory)
        try await manager.register(descriptor: descriptor)
        let lease = try await manager.reserve(request: proxyReservation(descriptor.packageID))
        let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
        let input = request()
        await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await manager.classify(request: input, session: session) }
        #expect(await manager.status(now: Date()).loadedPackages.contains(descriptor.packageID))
        let output = try await manager.classify(request: input, session: session)
        #expect(output.scores == [RuntimeScore(labelID: "a", value: 0.25)])
        #expect(await factory.loadCount() == 1)
        await manager.release(reservation: lease)
        _ = await manager.unloadIfIdle(packageID: descriptor.packageID)
    }
}
#endif
