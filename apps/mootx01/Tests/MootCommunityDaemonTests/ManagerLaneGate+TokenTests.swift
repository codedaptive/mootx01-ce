import Foundation
import Testing
@testable import MootCommunityDaemon

#if canImport(CommonCrypto)
@Suite("ManagerLaneGate+Token")
struct ManagerLaneGateTokenTests {
    @Test func missingAndUnknownTokens() async {
        let gate = managerTestGate()
        #expect(await managerRefusal { try await gate.authenticate(token: nil) } == .tokenMissing)
        #expect(await managerRefusal { try await gate.authenticate(token: "") } == .tokenMissing)
        #expect(await managerRefusal { try await gate.authenticate(token: "unknown") } == .tokenInvalid)
        #expect(await managerRefusal { _ = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)") } == .passwordNotSet)
    }

    @Test func idleTokenExpires() async throws {
        let clock = ManagerTestClock()
        let gate = managerTestGate(clock)
        try await managerSet(gate)
        let token = try await managerLogin(gate).token
        clock.advance(1801)
        #expect(await managerRefusal { try await gate.authenticate(token: token) } == .tokenInvalid)
    }

    @Test func absoluteTokenExpiryDespiteActivity() async throws {
        let clock = ManagerTestClock()
        let gate = managerTestGate(clock)
        try await managerSet(gate)
        let token = try await managerLogin(gate).token
        for _ in 0..<24 { clock.advance(1800); try await gate.authenticate(token: token) }
        clock.advance(1)
        #expect(await managerRefusal { try await gate.authenticate(token: token) } == .tokenInvalid)
    }

    @Test func ninthTokenEvictsOldest() async throws {
        let gate = managerTestGate()
        try await managerSet(gate)
        var tokens: [String] = []
        for _ in 0..<9 { tokens.append(try await managerLogin(gate).token) }
        #expect(await managerRefusal { try await gate.authenticate(token: tokens[0]) } == .tokenInvalid)
        try await gate.authenticate(token: tokens[8])
    }
}
#endif
