import Testing
@testable import AriaMCP
import AriaMCPWire
import AriaMCPTestSupport
import ServingLib

@Suite("ARIA v2 contradiction reference isolation", .serialized)
struct AriaV2ContradictionReferenceIsolationTests {
    @Test func separatelyConstructedDispatcherDoesNotExpireReference() async throws {
        let (kitA, handleA) = try await makeProposeEstate(owner: "reference-isolation-a")
        defer { Task { try? await kitA.close(handleA) } }
        let (kitB, handleB) = try await makeProposeEstate(owner: "reference-isolation-b")
        defer { Task { try? await kitB.close(handleB) } }
        let dispatcherA = makeProposeDispatcher(kitA, handleA)
        let dispatcherB = ToolDispatcher(kit: kitB, handle: handleB, serverIdentity: "user")

        let (reference, candidateID) = try await hunt(dispatcherA)
        _ = try await hunt(dispatcherB)
        let result = try await runPropose(dispatcherA, analysisRef: reference, candidateIDs: [candidateID])
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(data(of: result)?["candidates"]?.arrayValue?.first?.objectValue?["status"] == .string("created"))
    }

    @Test func registeringCopyRetainsOriginalReference() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "reference-registering")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let copy = dispatcher.registering(handle)

        let (reference, candidateID) = try await hunt(dispatcher)
        let result = try await runPropose(copy, analysisRef: reference, candidateIDs: [candidateID])
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(data(of: result)?["candidates"]?.arrayValue?.first?.objectValue?["status"] == .string("created"))
    }

    @Test func monitoringCopyRetainsOriginalReference() async throws {
        let (kit, handle) = try await makeProposeEstate(owner: "reference-monitoring")
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = makeProposeDispatcher(kit, handle)
        let copy = dispatcher.withMonitoringControl(nil)

        let (reference, candidateID) = try await hunt(dispatcher)
        let result = try await runPropose(copy, analysisRef: reference, candidateIDs: [candidateID])
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(data(of: result)?["candidates"]?.arrayValue?.first?.objectValue?["status"] == .string("created"))
    }

    private func hunt(_ dispatcher: ToolDispatcher) async throws -> (String, String) {
        let result = try await dispatcher.dispatch(name: "moot_hunt_contradictions", arguments: .object([:]))
        let body = try #require(data(of: result))
        let reference = try #require(body["analysis_ref"]?.stringValue)
        let first = try #require(body["candidates"]?.arrayValue?.first?.objectValue)
        let candidateID = try #require(first["candidate_id"]?.stringValue)
        return (reference, candidateID)
    }

    private func data(of result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }
}
