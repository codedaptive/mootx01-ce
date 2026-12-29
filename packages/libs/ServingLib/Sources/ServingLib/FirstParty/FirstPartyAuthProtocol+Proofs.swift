import Foundation
import SubstrateKernel

extension FirstPartyAuthProtocol {

    public static func serverProof(authKey: [UInt8], transcript: [UInt8], profile: ServingProfile) -> [UInt8] {
        GrantHKDF.hmac(key: authKey, data: domainPrefixed(profile.serverProofDomain, transcript))
    }

    public static func clientProof(authKey: [UInt8], transcript: [UInt8], profile: ServingProfile) -> [UInt8] {
        GrantHKDF.hmac(key: authKey, data: domainPrefixed(profile.clientProofDomain, transcript))
    }

    public static func establishmentProof(
        sessionKey: [UInt8], transcript: [UInt8], profile: ServingProfile
    ) -> [UInt8] {
        GrantHKDF.hmac(key: sessionKey, data: domainPrefixed(profile.establishedDomain, transcript))
    }

    private static func domainPrefixed(_ domain: String, _ body: [UInt8]) -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(domain)
        return encoder.bytes + body
    }
}
