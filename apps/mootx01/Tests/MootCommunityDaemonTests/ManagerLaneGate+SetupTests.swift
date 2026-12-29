import Foundation
import Testing
@testable import MootCommunityDaemon

#if canImport(CommonCrypto)
@Suite("ManagerLaneGate+Setup")
struct ManagerLaneGateSetupTests {
    @Test func setupRefusalsAndMalformedVerifierDoesNotConsumeWindowOrThrottle() async throws {
        let gate = managerTestGate()
        let verifier = try managerVerifier()
        #expect(await managerRefusal { try await gate.setVerifier(code: "x", salt: verifier.salt, iterations: 1, storedKey: verifier.storedKey, serverKey: verifier.serverKey) } == .noSetupWindow)
        let code = try await gate.openSetupWindow()
        #expect(await managerRefusal { try await gate.setVerifier(code: "wrong", salt: verifier.salt, iterations: 1, storedKey: verifier.storedKey, serverKey: verifier.serverKey) } == .setupCodeWrong)
        let bad = [(Data(), 1, verifier.storedKey, verifier.serverKey), (verifier.salt, 2, verifier.storedKey, verifier.serverKey), (verifier.salt, 1, Data(), verifier.serverKey), (verifier.salt, 1, verifier.storedKey, Data())]
        for _ in 0..<2 {
            for (salt, count, stored, server) in bad {
                #expect(await managerRefusal { try await gate.setVerifier(code: code, salt: salt, iterations: count, storedKey: stored, serverKey: server) } == .verifierMalformed)
            }
        }
        try await gate.setVerifier(code: code, salt: verifier.salt, iterations: 1, storedKey: verifier.storedKey, serverKey: verifier.serverKey)
        try await gate.authenticate(token: try await managerLogin(gate).token)
    }

    @Test func resetRevokesTokens() async throws {
        let gate = managerTestGate()
        try await managerSet(gate)
        let token = try await managerLogin(gate).token
        try await managerSet(gate, password: "replacement-password")
        #expect(await managerRefusal { try await gate.authenticate(token: token) } == .tokenInvalid)
    }
}
#endif
