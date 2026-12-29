import Foundation
import ServingLib
import SubstrateKernel

extension FirstPartyAuthProtocolTests {

    static func sessionVectors(_ inputs: ComputedVectorInputs) -> [String: Any] {
        let encodedSessionID = FirstPartyAuthProtocol.base64URLEncode(inputs.sessionID)
        return [
            "clientNonceHex": hex(inputs.clientNonce),
            "serverNonceHex": hex(inputs.serverNonce),
            "sessionIdentifierHex": hex(inputs.sessionID),
            "sessionIdentifierBase64URL": encodedSessionID,
            "authorizationHeaderValue": "\(inputs.profile.authorizationScheme) \(encodedSessionID)",
            "issuedAt": inputs.issuedAt,
            "idleExpiry": inputs.idleExpiry,
            "absoluteExpiry": inputs.absoluteExpiry,
            "transcriptHex": hex(inputs.transcript),
            "transcriptDigestHex": hex(SHA256.hash(inputs.transcript)),
            "authKeyHex": hex(inputs.authKey),
            "sessionKeyHex": hex(inputs.sessionKey),
            "serverProofHex": hex(FirstPartyAuthProtocol.serverProof(
                authKey: inputs.authKey, transcript: inputs.transcript, profile: inputs.profile)),
            "clientProofHex": hex(FirstPartyAuthProtocol.clientProof(
                authKey: inputs.authKey, transcript: inputs.transcript, profile: inputs.profile)),
            "establishmentProofHex": hex(FirstPartyAuthProtocol.establishmentProof(
                sessionKey: inputs.sessionKey, transcript: inputs.transcript, profile: inputs.profile)),
        ]
    }
}
