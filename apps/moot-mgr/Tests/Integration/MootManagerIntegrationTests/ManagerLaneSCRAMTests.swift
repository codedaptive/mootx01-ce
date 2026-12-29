import Foundation
import Testing
@testable import MootManager

@Suite
struct ManagerLaneSCRAMTests {
    private struct Fixtures: Decodable {
        struct RFC7677: Decodable {
            let password, salt: String
            let iterations: Int
            let saltedPassword, clientKey, storedKey, serverKey: String
            let username, clientNonce, clientFirstBare, serverFirst: String
            let clientFinal, serverSignature, serverFinal: String
        }
        struct IterationPolicy: Decodable {
            let clientNonce: String
            let refused, accepted: [String]
        }
        struct InvalidServerFirst: Decodable {
            let clientNonce: String
            let cases: [String]
        }
        struct UnverifiedServerFinal: Decodable {
            let expected: String
            let cases: [String]
        }
        struct NonSHA256ServerFinal: Decodable {
            let serverFinal, expected: String
        }
        struct SASLName: Decodable {
            let username, nonce, clientFirstBare: String
        }
        let rfc7677: RFC7677
        let iterationPolicy: IterationPolicy
        let invalidServerFirst: InvalidServerFirst
        let unverifiedServerFinal: UnverifiedServerFinal
        let nonSha256ServerFinal: NonSHA256ServerFinal
        let saslnameEscaping: [SASLName]
    }

    private func fixtures() throws -> Fixtures {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../../Tests/Fixtures/manager-lane-scram-vectors.json")
        return try JSONDecoder().decode(Fixtures.self, from: Data(contentsOf: url))
    }

    @Test func rfc7677Vector() throws {
        let vector = try fixtures().rfc7677
        let salt = try #require(Data(base64Encoded: vector.salt))
        let salted = try #require(ManagerLaneSCRAM.saltedPassword(password: vector.password, salt: salt, iterations: vector.iterations))
        #expect(salted.base64EncodedString() == vector.saltedPassword)
        let keys = ManagerLaneSCRAM.keys(saltedPassword: salted)
        #expect(keys.clientKey.base64EncodedString() == vector.clientKey)
        #expect(keys.storedKey.base64EncodedString() == vector.storedKey)
        #expect(keys.serverKey.base64EncodedString() == vector.serverKey)
        let sf = try ManagerLaneSCRAM.parseServerFirst(vector.serverFirst, clientNonce: vector.clientNonce)
        let clientFirst = ManagerLaneSCRAM.clientFirstBare(username: vector.username, nonce: vector.clientNonce)
        #expect(clientFirst == vector.clientFirstBare)
        let result = ManagerLaneSCRAM.clientFinal(keys: keys, clientFirstBare: clientFirst, serverFirst: sf)
        #expect(result.message == vector.clientFinal)
        #expect(result.serverSignature.base64EncodedString() == vector.serverSignature)
        try ManagerLaneSCRAM.verifyServerFinal(vector.serverFinal, expected: result.serverSignature)
    }

    @Test func iterationPolicy() throws {
        let vector = try fixtures().iterationPolicy
        for raw in vector.refused {
            let sf = try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: vector.clientNonce)
            #expect(throws: ManagerLaneError.weakVerifier) { try ManagerLaneSCRAM.checkPolicy(sf) }
        }
        for raw in vector.accepted {
            let sf = try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: vector.clientNonce)
            #expect(throws: Never.self) { try ManagerLaneSCRAM.checkPolicy(sf) }
        }
    }

    @Test func rejectsInvalidServerFirst() throws {
        let vector = try fixtures().invalidServerFirst
        for raw in vector.cases {
            #expect(throws: ManagerLaneError.badResponse) { try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: vector.clientNonce) }
        }
    }

    @Test func rejectsUnverifiedServerFinal() throws {
        let vector = try fixtures().unverifiedServerFinal
        let expected = try #require(Data(base64Encoded: vector.expected))
        for raw in vector.cases {
            #expect(throws: ManagerLaneError.daemonNotVerified) { try ManagerLaneSCRAM.verifyServerFinal(raw, expected: expected) }
        }
    }

    @Test func rejectsNonSHA256ServerFinal() throws {
        let vector = try fixtures().nonSha256ServerFinal
        let expected = try #require(Data(base64Encoded: vector.expected))
        #expect(throws: ManagerLaneError.daemonNotVerified) {
            try ManagerLaneSCRAM.verifyServerFinal(vector.serverFinal, expected: expected)
        }
    }

    @Test func saslnameEscaping() throws {
        for vector in try fixtures().saslnameEscaping {
            if vector.username.isEmpty {
                #expect(ManagerLaneSCRAM.clientFirstBare(nonce: vector.nonce) == vector.clientFirstBare)
            } else {
                #expect(ManagerLaneSCRAM.clientFirstBare(username: vector.username, nonce: vector.nonce) == vector.clientFirstBare)
            }
        }
    }
}
