import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("mootai wire refused load")
struct MootAIWireRefusedLoadTests {
    private typealias P = MootAIProtocol

    @Test("a refused descriptor's load answers unsupportedPackage with no errorCode whatever the package's state, and a loaded package is still served", arguments: [
        RefusedLoadSetup.hostedFresh, .notHostedOff, .notHostedWaiting, .loaderWaiting, .loaderOff,
    ])
    func aRefusedDescriptorLoadAnswersWithNoErrorCode(_ setup: RefusedLoadSetup) async throws {
        let served = try HostableDescriptor.make()
        let calls = LoaderCalls()
        let host: ModelHost
        switch setup {
        case .hostedFresh:
            host = Self.servingHost(calls: calls)
            _ = try await host.loadBackend(served, judgeTemplateSHA256: nil)
        case .notHostedOff:
            host = ModelHost(loaders: ModelHostLoaders())
            await host.record("p", failure: ModelHostError.notHosted("p"))
        case .notHostedWaiting:
            host = ModelHost(loaders: ModelHostLoaders())
            await host.record("p", failure: ModelEngineRefusal(model: "p", reason: "no ANE resources"))
        case .loaderWaiting:
            host = Self.servingHost()
            await host.record("p", failure: ModelEngineRefusal(model: "p", reason: "no ANE resources"))
        case .loaderOff:
            host = Self.servingHost()
            await host.record("p", failure: RuntimeFailure.unsupportedPackage)
        }

        let prior = await host.loadStates().first { $0.model == "p" }
        let answer = await MootAIWire.refusedLoadAnswer(Self.refusedLoad(packageID: "p"), host: host)
        if setup != .hostedFresh {
            #expect(await host.loadStates().first { $0.model == "p" } == prior)
        }
        #expect(answer.requestID == 9)
        #expect(answer.runtimeFailure == "unsupportedPackage")
        #expect(answer.error == "unsupportedPackage")
        #expect(answer.errorCode == nil)

        guard setup == .hostedFresh else { return }
        #expect(await calls.count("p") == 0)
        #expect(await calls.count(served.packageID) == 1)
        let classify = P.Request(protocolVersion: P.version, requestID: 10, classify: .init(packageID: served.packageID,
            text: "t", labels: [], multiLabel: false, taskRecipe: "r", limit: 1, deadlineUnixMilliseconds: 0))
        let classified = await MootAIWire.answer(classify, host: host)
        #expect(classified.classification != nil)
        #expect(classified.error == nil)
    }

    @Test func aRefusedFramePreservesWaitingState() async throws {
        let pipe = Pipe()
        defer { try? pipe.fileHandleForReading.close(); try? pipe.fileHandleForWriting.close() }
        try writeFrame(refusedFixture, to: pipe.fileHandleForWriting)
        guard case .refusedClassifierLoad(let refused) = try MootAIProtocol.readRequest(from: pipe.fileHandleForReading) else {
            Issue.record("Expected a refused classifier load")
            return
        }
        let registration = ModelBackendRegistration(name: "kelvin", matches: { descriptor in
            descriptor.supportedTaskKinds.contains { Array($0.utf8) == Array("\u{212A}".utf8) }
        }, load: { _, _ in (ServingWireBackend(), nil) })
        let host = ModelHost(loaders: ModelHostLoaders(backendRegistrations: [registration]))
        await host.record("p", failure: ModelEngineRefusal(model: "p", reason: "no ANE resources"))
        let prior = await host.loadStates().first { $0.model == "p" }
        let answer = await MootAIWire.refusedLoadAnswer(refused, host: host)
        #expect(answer.runtimeFailure == "unsupportedPackage")
        #expect(answer.error == "unsupportedPackage")
        #expect(answer.errorCode == nil)
        #expect(await host.loadStates().first { $0.model == "p" } == prior)
    }

    @Test("a refused descriptor's load is answered by version, then by operation count, and records nothing", arguments: [
        ("another version", UInt32(5), 1, "unsupported mootai protocol 5"),
        ("two operations", 6, 2, "mootai request must select exactly one operation"),
        ("another version, two operations", 5, 2, "unsupported mootai protocol 5"),
    ])
    func aRefusedLoadIsAnsweredByVersionThenOperationCount(_ name: String, _ version: UInt32, _ operationCount: Int,
                                                           _ error: String) async {
        let host = Self.servingHost()
        let answer = await MootAIWire.refusedLoadAnswer(
            Self.refusedLoad(version: version, operationCount: operationCount, packageID: "p"), host: host)
        #expect(answer.requestID == 9)
        #expect(answer.error == error)
        #expect(answer.runtimeFailure == nil)
        #expect(answer.errorCode == nil)
        #expect(await host.loadStates() == [])
    }

    @Test("a refused load leaves a loaded package running and serving")
    func aRefusedLoadOfALoadedPackageLeavesItServing() async throws {
        let host = Self.servingHost()
        let descriptor = try HostableDescriptor.make()
        let packageID = descriptor.packageID
        #expect(await MootAIWire.answer(Self.load(descriptor), host: host).error == nil)
        let answer = await MootAIWire.refusedLoadAnswer(Self.refusedLoad(packageID: packageID), host: host)
        #expect(answer.requestID == 9)
        #expect(answer.acknowledgedPackageID == nil)
        #expect(answer.runtimeFailure == "unsupportedPackage")
        #expect(answer.error == "unsupportedPackage")
        #expect(answer.errorCode == nil)
        #expect(await host.loadStates().first { $0.model == packageID }?.state == .running)
        let classify = P.Request(protocolVersion: P.version, requestID: 10, classify: .init(packageID: packageID,
            text: "t", labels: [], multiLabel: false, taskRecipe: "r", limit: 1, deadlineUnixMilliseconds: 0))
        let classified = await MootAIWire.answer(classify, host: host)
        #expect(classified.classification != nil)
        #expect(classified.error == nil)
    }

    @Test("a refused load does not join or disturb a load in flight")
    func aRefusedLoadDoesNotJoinTheLoadInFlight() async throws {
        let joined = try await Self.joinedLoad()
        #expect(joined.refused.requestID == 9)
        #expect(joined.refused.acknowledgedPackageID == nil)
        #expect(joined.refused.runtimeFailure == "unsupportedPackage")
        #expect(joined.refused.error == "unsupportedPackage")
        #expect(joined.refused.errorCode == nil)
        #expect(joined.loaded.acknowledgedPackageID == joined.packageID)
        #expect(joined.loaded.error == nil)
        #expect(await joined.host.loadStates().first { $0.model == joined.packageID }?.state == .running)
    }
}
