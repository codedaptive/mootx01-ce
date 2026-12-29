import Foundation
import SubstrateKernel

extension FirstPartyAuthProtocol {

    public static func requestMAC(
        sessionKey: [UInt8],
        sessionIdentifier: [UInt8],
        sequence: UInt64,
        method: String,
        path: String,
        contentType: String,
        body: Data,
        profile: ServingProfile
    ) -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(profile.requestDomain)
        encoder.appendBytes(sessionIdentifier)
        encoder.appendUInt64(sequence)
        encoder.appendString(method)
        encoder.appendString(path)
        encoder.appendString(contentType)
        encoder.appendBytes(SHA256.hash(Array(body)))
        return GrantHKDF.hmac(key: sessionKey, data: encoder.bytes)
    }

    public static func responseMAC(
        sessionKey: [UInt8],
        sessionIdentifier: [UInt8],
        sequence: UInt64,
        status: UInt16,
        contentType: String,
        body: Data,
        profile: ServingProfile
    ) -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(profile.responseDomain)
        encoder.appendBytes(sessionIdentifier)
        encoder.appendUInt64(sequence)
        encoder.appendUInt16(status)
        encoder.appendString(contentType)
        encoder.appendBytes(SHA256.hash(Array(body)))
        return GrantHKDF.hmac(key: sessionKey, data: encoder.bytes)
    }
}
