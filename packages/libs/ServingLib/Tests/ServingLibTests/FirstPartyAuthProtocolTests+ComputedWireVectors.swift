import Foundation
import ServingLib
import SubstrateKernel

extension FirstPartyAuthProtocolTests {

    private static let okBodyUTF8 = #"{"jsonrpc":"2.0","id":1,"result":{}}"#
    private static let unauthorizedBodyUTF8 = #"{"error":"unauthorized"}"#

    static func requestVectors(_ inputs: ComputedVectorInputs) -> [[String: Any]] {
        let bodies: [(UInt64, String)] = [
            (1, #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#),
            (2, #"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#),
            (5, #"{"jsonrpc":"2.0","id":5,"method":"ping"}"#),
            (3, #"{"jsonrpc":"2.0","id":3,"method":"ping"}"#),
            (4, #"{"jsonrpc":"2.0","method":"notifications/initialized"}"#),
        ]
        return bodies.map { sequence, body in
            let data = Data(body.utf8)
            let mac = requestMAC(inputs, sequence: sequence, body: data)
            return [
                "sequence": sequence,
                "sequenceHeader": FirstPartyAuthProtocol.formatSequenceHeader(sequence),
                "bodyUTF8": body,
                "bodySHA256Hex": hex(SHA256.hash(Array(data))),
                "macHex": hex(mac),
                "macBase64URL": FirstPartyAuthProtocol.base64URLEncode(mac),
            ]
        }
    }

    static func responseVectors(_ inputs: ComputedVectorInputs) -> [[String: Any]] {
        let cases: [(UInt64, UInt16, String, String)] = [
            (1, 200, FirstPartyAuthProtocol.contentType, okBodyUTF8),
            (4, 204, "", ""),
            (2, 401, FirstPartyAuthProtocol.contentType, unauthorizedBodyUTF8),
        ]
        return cases.map { sequence, status, contentType, body in
            let mac = FirstPartyAuthProtocol.responseMAC(
                sessionKey: inputs.sessionKey, sessionIdentifier: inputs.sessionID, sequence: sequence,
                status: status, contentType: contentType, body: Data(body.utf8), profile: inputs.profile
            )
            return [
                "sequence": sequence, "status": Int(status),
                "contentType": contentType,
                "bodyUTF8": body,
                "macHex": hex(mac),
                "macBase64URL": FirstPartyAuthProtocol.base64URLEncode(mac),
            ]
        }
    }

    static func negativeVectors(_ inputs: ComputedVectorInputs) -> [String: Any] {
        var flippedDescriptor = inputs.descriptor
        flippedDescriptor.descriptorMAC[0] ^= 0x01
        var flippedTranscript = inputs.transcript
        flippedTranscript[0] ^= 0x01
        var flippedBody = Data(#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.utf8)
        flippedBody[0] ^= 0x01

        return [
            "descriptorMACBit0FlippedDigestHex": hex(flippedDescriptor.digest(profile: inputs.profile)),
            "transcriptBit0FlippedServerProofHex": hex(FirstPartyAuthProtocol.serverProof(
                authKey: inputs.authKey, transcript: flippedTranscript, profile: inputs.profile)),
            "requestBodyBit0FlippedMACHex": hex(requestMAC(inputs, sequence: 1, body: flippedBody)),
            "responseStatusMutated401MACHex": hex(FirstPartyAuthProtocol.responseMAC(
                sessionKey: inputs.sessionKey, sessionIdentifier: inputs.sessionID, sequence: 1,
                status: 401, contentType: FirstPartyAuthProtocol.contentType,
                body: Data(okBodyUTF8.utf8), profile: inputs.profile
            )),
        ]
    }

    private static func requestMAC(_ inputs: ComputedVectorInputs, sequence: UInt64, body: Data) -> [UInt8] {
        FirstPartyAuthProtocol.requestMAC(
            sessionKey: inputs.sessionKey, sessionIdentifier: inputs.sessionID, sequence: sequence,
            method: FirstPartyAuthProtocol.requestMethod,
            path: inputs.profile.requestPath,
            contentType: FirstPartyAuthProtocol.contentType,
            body: body,
            profile: inputs.profile
        )
    }
}
