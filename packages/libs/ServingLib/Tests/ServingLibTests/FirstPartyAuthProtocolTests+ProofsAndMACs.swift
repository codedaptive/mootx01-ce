import Testing
import Foundation
import ServingLib
import ServingLibTestSupport
import SubstrateKernel

extension FirstPartyAuthProtocolTests {

    private static func sampleAuthKey() -> [UInt8] {
        FirstPartyAuthProtocol.authKey(
            installationRoot: fixedRoot,
            descriptorDigest: vectorDescriptor(mac: [UInt8](repeating: 0x11, count: 32)).digest(profile: .mootx01),
            profile: .mootx01
        )
    }

    @Test("Server and client proofs are distinct over an identical transcript")
    func proofsAreDomainSeparated() {
        let transcript = Self.sampleTranscript()
        let authKey = Self.sampleAuthKey()
        let server = FirstPartyAuthProtocol.serverProof(authKey: authKey, transcript: transcript, profile: .mootx01)
        let client = FirstPartyAuthProtocol.clientProof(authKey: authKey, transcript: transcript, profile: .mootx01)
        #expect(server != client)
        #expect(server.count == 32)
        #expect(client.count == 32)
    }

    @Test("Session key is derived from SHA-256 of the transcript, not the transcript")
    func sessionKeyDerivation() {
        let transcript = Self.sampleTranscript()
        let sessionKey = FirstPartyAuthProtocol.sessionKey(
            installationRoot: Self.fixedRoot, transcript: transcript, profile: .mootx01
        )
        let expected = GrantHKDF.deriveKey(
            inputKeyMaterial: Self.fixedRoot,
            salt: SHA256.hash(transcript),
            info: Array("MOOTX01-REQUEST-SESSION-v1".utf8),
            outputByteCount: 32
        )
        #expect(sessionKey == expected)
        #expect(sessionKey != Self.sampleAuthKey())
    }

    @Test("Establishment proof is taken under the session key, not the auth key")
    func establishmentProofUsesSessionKey() {
        let transcript = Self.sampleTranscript()
        let sessionKey = FirstPartyAuthProtocol.sessionKey(
            installationRoot: Self.fixedRoot, transcript: transcript, profile: .mootx01
        )
        let proof = FirstPartyAuthProtocol.establishmentProof(
            sessionKey: sessionKey, transcript: transcript, profile: .mootx01
        )
        #expect(proof != FirstPartyAuthProtocol.establishmentProof(
            sessionKey: Self.sampleAuthKey(), transcript: transcript, profile: .mootx01))
    }

    @Test("Request MAC covers method, path, content type, and body — not just the body")
    func requestMACFieldCoverage() {
        let key = [UInt8](repeating: 0x5A, count: 32)
        let session = [UInt8](repeating: 0x07, count: 16)
        let body = Data(#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.utf8)
        func mac(
            _ sessionID: [UInt8], _ sequence: UInt64, _ method: String, _ path: String,
            _ contentType: String, _ body: Data
        ) -> [UInt8] {
            FirstPartyAuthProtocol.requestMAC(
                sessionKey: key, sessionIdentifier: sessionID, sequence: sequence,
                method: method, path: path, contentType: contentType, body: body, profile: .mootx01
            )
        }

        let base = mac(session, 1, "POST", "/mcp/first-party", "application/json", body)
        #expect(base != mac(session, 2, "POST", "/mcp/first-party", "application/json", body))
        #expect(base != mac(session, 1, "PUT", "/mcp/first-party", "application/json", body))
        #expect(base != mac(session, 1, "POST", "/mcp/first-party/session/challenge", "application/json", body))
        #expect(base != mac(session, 1, "POST", "/mcp/first-party", "text/plain", body))
        #expect(base != mac(session, 1, "POST", "/mcp/first-party", "application/json",
                            Data(#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#.utf8)))
        #expect(base != mac([UInt8](repeating: 0x08, count: 16), 1, "POST", "/mcp/first-party",
                            "application/json", body))
    }

    @Test("Response MAC covers status, content type, sequence, and body")
    func responseMACFieldCoverage() {
        let key = [UInt8](repeating: 0x5A, count: 32)
        let session = [UInt8](repeating: 0x07, count: 16)
        let body = Data(#"{"jsonrpc":"2.0","id":1,"result":{}}"#.utf8)
        func mac(_ sequence: UInt64, _ status: UInt16, _ contentType: String, _ body: Data) -> [UInt8] {
            FirstPartyAuthProtocol.responseMAC(
                sessionKey: key, sessionIdentifier: session, sequence: sequence,
                status: status, contentType: contentType, body: body, profile: .mootx01
            )
        }

        let base = mac(1, 200, "application/json", body)
        #expect(base != mac(1, 401, "application/json", body))
        #expect(base != mac(2, 200, "application/json", body))
        #expect(base != mac(1, 200, "", body))
        #expect(base != mac(1, 200, "application/json", Data()))
    }

    @Test("Request and response MACs over identical material are distinct")
    func requestAndResponseAreDomainSeparated() {
        let key = [UInt8](repeating: 0x5A, count: 32)
        let session = [UInt8](repeating: 0x07, count: 16)
        let request = FirstPartyAuthProtocol.requestMAC(
            sessionKey: key, sessionIdentifier: session, sequence: 1,
            method: "POST", path: "/mcp/first-party",
            contentType: "application/json", body: Data(), profile: .mootx01
        )
        let response = FirstPartyAuthProtocol.responseMAC(
            sessionKey: key, sessionIdentifier: session, sequence: 1,
            status: 200, contentType: "application/json", body: Data(), profile: .mootx01
        )
        #expect(request != response)
    }
}
