import Testing
@testable import AriaMCP

@Suite("ManagerLaneCapability")
struct FirstPartyAuthServerManagerLaneCapabilityTests {
    @Test(arguments: [false, true])
    func managerLaneCapability(rootFails: Bool) async throws {
        let provider: any FirstPartyRootProviding = rootFails
            ? FailingFirstPartyRootProvider(error: .rootUnavailable)
            : FixedFirstPartyRootProvider(root: [UInt8](repeating: 7, count: 32))
        let server = FirstPartyAuthServer(
            rootProvider: provider,
            descriptor: FirstPartyVectorFixture.vectorDescriptor(),
            serverName: "ARIA_MCP",
            now: { 1_766_000_000 },
            randomBytes: { count in [UInt8](repeating: 7, count: count) }
        )
        if rootFails {
            await #expect(throws: FirstPartyAuthError.rootUnavailable) {
                try await server.managerLaneCapability()
            }
        } else {
            _ = try await server.managerLaneCapability()
        }
        await #expect(throws: FirstPartyManagerLaneCapabilityError.alreadyIssued) {
            try await server.managerLaneCapability()
        }
    }

    @Test func concurrentManagerLaneCapability() async {
        let gate = RootGate()
        let server = FirstPartyAuthServer(
            rootProvider: GatedRootProvider(root: [UInt8](repeating: 7, count: 32), gate: gate),
            descriptor: FirstPartyVectorFixture.vectorDescriptor(),
            serverName: "ARIA_MCP",
            now: { 1_766_000_000 },
            randomBytes: { count in [UInt8](repeating: 7, count: count) }
        )
        let attempt: @Sendable () async -> String = {
            do {
                _ = try await server.managerLaneCapability()
                return "success"
            } catch FirstPartyManagerLaneCapabilityError.alreadyIssued {
                return "alreadyIssued"
            } catch {
                return "unexpected: \(error)"
            }
        }
        let first = Task { await attempt() }
        #expect(await gate.waitUntilWaiting(atLeast: 1))
        let second = Task { await attempt() }
        // If both calls reach the root, release them instead of hanging.
        let releaseIfBothPark = Task {
            while !Task.isCancelled {
                if await gate.waitingCount >= 2 {
                    await gate.open()
                    return
                }
                await Task.yield()
            }
        }
        let secondResult = await second.value
        await gate.open()
        releaseIfBothPark.cancel()
        await releaseIfBothPark.value
        let results = [await first.value, secondResult].sorted()
        #expect(results == ["alreadyIssued", "success"])
    }
}
