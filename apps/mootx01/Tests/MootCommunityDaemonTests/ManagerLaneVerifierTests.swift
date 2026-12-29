import Foundation
import Testing
@testable import MootCommunityDaemon

@Suite struct ManagerLaneVerifierTests {
    @Test func jsonEncodingUsesExactlyTheContractFieldsAndBase64() throws {
        let verifier = ManagerLaneVerifier(
            algorithm: "scram-sha-256", iterations: 600_000,
            salt: Data([0, 1, 2]), storedKey: Data([255, 254]), serverKey: Data([16, 32, 48]))
        let data = try JSONEncoder().encode(verifier)
        let object = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(Set(object.keys) == Set(["algorithm", "iterations", "salt", "storedKey", "serverKey"]))
        #expect(object["algorithm"] as? String == "scram-sha-256")
        #expect(object["iterations"] as? Int == 600_000)
        #expect(object["salt"] as? String == "AAEC")
        #expect(object["storedKey"] as? String == "//4=")
        #expect(object["serverKey"] as? String == "ECAw")
    }

    @Test func jsonRoundTripPreservesEachField() throws {
        let input = Data(#"{"algorithm":"scram-sha-256","iterations":600000,"salt":"AAEC","storedKey":"//4=","serverKey":"ECAw"}"#.utf8)
        let decoded = try JSONDecoder().decode(ManagerLaneVerifier.self, from: input)
        #expect(decoded.algorithm == "scram-sha-256")
        #expect(decoded.iterations == 600_000)
        #expect(decoded.salt == Data([0, 1, 2]))
        #expect(decoded.storedKey == Data([255, 254]))
        #expect(decoded.serverKey == Data([16, 32, 48]))
        let again = try JSONDecoder().decode(ManagerLaneVerifier.self, from: JSONEncoder().encode(decoded))
        #expect(again == decoded)
    }
}
