import Foundation
import Testing
@testable import MootCommunityDaemon

#if !canImport(CommonCrypto)
@Suite("ManagerLane unavailable crypto")
struct ManagerLaneUnavailableTests {
    @Test func unavailablePrimitivesRefuseGateOperations() async {
        let gate = managerTestGate()
        #expect(await managerRefusal { _ = try await gate.startExchange(clientFirst: "n,,n=,r=AQEBAQEBAQEBAQEBAQEBAQEB") } == .unavailable)
        // A finish takes its exchange before the primitives are checked, and without them
        // no exchange can be opened, so a finish refuses the unknown exchange.
        #expect(await managerRefusal { _ = try await gate.finishExchange(exchange: "x", clientFinal: "x") } == .exchangeInvalid)
        #expect(await managerRefusal { try await gate.setVerifier(code: nil, salt: Data(), iterations: 1, storedKey: Data(), serverKey: Data()) } == .unavailable)
    }
}
#endif
