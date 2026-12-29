import Foundation
import Testing
@testable import MootCommunityDaemon

@Suite("ManagerLane verifier decoding")
struct FileManagerLaneVerifierStoreTests {
    private let verifier = ManagerLaneVerifier(
        algorithm: "scram-sha-256", iterations: 600_000,
        salt: Data(repeating: 1, count: 16),
        storedKey: Data(repeating: 2, count: 32),
        serverKey: Data(repeating: 3, count: 32)
    )

    @Test func validEncodingReturnsVerifier() throws {
        let encoded = try JSONEncoder().encode(verifier)
        #expect(try FileManagerLaneVerifierStore.decodeVerifier(encoded) == verifier)
    }

    @Test func verifierAt4096BytesIsAccepted() throws {
        var encoded = try JSONEncoder().encode(verifier)
        encoded.append(Data(repeating: 0x20, count: 4096 - encoded.count))
        #expect(encoded.count == 4096)
        #expect(try FileManagerLaneVerifierStore.decodeVerifier(encoded) == verifier)
    }

    @Test func verifierAt4097BytesIsRejected() throws {
        var encoded = try JSONEncoder().encode(verifier)
        encoded.append(Data(repeating: 0x20, count: 4097 - encoded.count))
        #expect(encoded.count == 4097)
        #expect(throws: (any Error).self) {
            try FileManagerLaneVerifierStore.decodeVerifier(encoded)
        }
    }

    @Test func earlierVerifierFormatIsRejected() {
        let earlier = Data(#"{"algorithm":"scram-sha-256","iterations":600000,"salt":"AQEBAQEBAQEBAQEBAQEBAQ==","derivedKey":"AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI="}"#.utf8)
        #expect(throws: (any Error).self) {
            try FileManagerLaneVerifierStore.decodeVerifier(earlier)
        }
    }

    @Test func garbageIsRejected() {
        #expect(throws: (any Error).self) {
            try FileManagerLaneVerifierStore.decodeVerifier(Data("not JSON".utf8))
        }
    }
}
