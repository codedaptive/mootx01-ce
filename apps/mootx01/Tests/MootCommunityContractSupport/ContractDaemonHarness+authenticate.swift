import Foundation
import AriaMCP
import MootDaemonProvider
import ServingLib

extension ContractDaemonHarness {

    func authenticate() throws -> AuthenticatedSession {
        guard let d = descriptor else {
            throw HarnessError.authFailed("descriptor not loaded — call start() first")
        }

        let origin = "http://127.0.0.1:\(boundPort)"
        let installationRoot = Self.testRoot
        let descriptorDigest = d.digest(profile: .mootx01)

        let clientNonce = (0..<FirstPartyAuthProtocol.nonceByteCount).map { _ in UInt8.random(in: 0...255) }
        let challengeBody: [String: String] = [
            "clientNonce": FirstPartyAuthProtocol.base64URLEncode(clientNonce),
            "descriptorDigest": FirstPartyAuthProtocol.base64URLEncode(descriptorDigest),
        ]
        let challengeData = try JSONSerialization.data(withJSONObject: challengeBody, options: [.sortedKeys])
        let challengeURL = URL(string: origin + ServingProfile.mootx01.challengePath)!
        let challengeResp = try syncHTTPPost(url: challengeURL, body: challengeData)
        guard let challengeObj = try? JSONSerialization.jsonObject(with: challengeResp.body) as? [String: Any],
              let sessRaw   = challengeObj["sessionIdentifier"] as? String,
              let sNonceRaw = challengeObj["serverNonce"] as? String,
              let issuedAt  = (challengeObj["issuedAt"] as? NSNumber).map({ UInt64(exactly: $0.uint64Value) }) ?? nil,
              let idleExp   = (challengeObj["idleExpiry"] as? NSNumber).map({ UInt64(exactly: $0.uint64Value) }) ?? nil,
              let absExp    = (challengeObj["absoluteExpiry"] as? NSNumber).map({ UInt64(exactly: $0.uint64Value) }) ?? nil,
              let sProofRaw = challengeObj["serverProof"] as? String,
              let sessionIdentifier = FirstPartyAuthProtocol.base64URLDecode(sessRaw),
              let serverNonce       = FirstPartyAuthProtocol.base64URLDecode(sNonceRaw),
              let serverProof       = FirstPartyAuthProtocol.base64URLDecode(sProofRaw)
        else {
            throw HarnessError.authFailed("bad challenge response: \(String(decoding: challengeResp.body, as: UTF8.self))")
        }

        let transcript = FirstPartyAuthProtocol.sessionTranscript(
            descriptorDigest: descriptorDigest,
            providerIdentifier: d.providerIdentifier,
            serviceIdentifier: d.serviceIdentifier,
            endpoint: d.endpoint,
            instanceIdentifier: d.instanceIdentifier,
            estateIdentifier: d.estateIdentifier,
            binaryVersion: d.binaryVersion,
            descriptorSchemaVersion: d.schemaVersion,
            contractRevision: d.contractRevision,
            mcpProtocolVersion: d.mcpProtocolVersion,
            credentialGeneration: d.credentialGeneration,
            descriptorGeneration: d.descriptorGeneration,
            clientNonce: clientNonce,
            serverNonce: serverNonce,
            sessionIdentifier: sessionIdentifier,
            issuedAt: issuedAt,
            idleExpiry: idleExp,
            absoluteExpiry: absExp,
            profile: .mootx01
        )
        let authKey = FirstPartyAuthProtocol.authKey(
            installationRoot: installationRoot, descriptorDigest: descriptorDigest, profile: .mootx01
        )
        let expectedServerProof = FirstPartyAuthProtocol.serverProof(authKey: authKey, transcript: transcript, profile: .mootx01)
        guard FirstPartyAuthProtocol.constantTimeEquals(expectedServerProof, serverProof) else {
            throw HarnessError.authFailed("server proof verification failed")
        }

        let clientProof = FirstPartyAuthProtocol.clientProof(authKey: authKey, transcript: transcript, profile: .mootx01)
        let establishBody: [String: String] = [
            "sessionIdentifier": FirstPartyAuthProtocol.base64URLEncode(sessionIdentifier),
            "clientProof": FirstPartyAuthProtocol.base64URLEncode(clientProof),
        ]
        let establishData = try JSONSerialization.data(withJSONObject: establishBody, options: [.sortedKeys])
        let establishURL = URL(string: origin + ServingProfile.mootx01.establishPath)!
        let establishResp = try syncHTTPPost(url: establishURL, body: establishData)
        guard (try? JSONSerialization.jsonObject(with: establishResp.body) as? [String: Any])?["establishmentProof"] != nil else {
            throw HarnessError.authFailed("bad establish response")
        }

        let sessionKey = FirstPartyAuthProtocol.sessionKey(
            installationRoot: installationRoot, transcript: transcript, profile: .mootx01
        )

        return AuthenticatedSession(
            sessionIdentifier: sessionIdentifier,
            sessionKey: sessionKey,
            origin: origin,
            requestPath: ServingProfile.mootx01.requestPath
        )
    }
}
