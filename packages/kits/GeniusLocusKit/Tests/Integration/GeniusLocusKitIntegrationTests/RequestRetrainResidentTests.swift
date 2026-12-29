import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit

@Suite("Resident retrain requests")
struct RequestRetrainResidentTests {
    @Test("transport and pending requests", arguments: ["stdio", "busy", "pending"])
    func requestRetrainIfResident(_ row: String) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await kit.registerCorpus(corpus, for: handle)
        if row != "stdio" { await kit.setServeTransport(handle, .resident) }
        if row == "busy" { kit.foregroundGate.enter() }
        if row == "pending" { #expect(await kit.requestRetrainIfResident(handle, now: now)) }
        let queued = await kit.requestRetrainIfResident(handle, now: now)
        if row == "busy" { kit.foregroundGate.leave() }
        #expect(queued == (row == "pending"))
        try await kit.close(handle)
    }
}
