import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

extension ProviderPreference {

    // MARK: MAC input

    /// The transcript fields, in fixed frozen MAC-input order.
    ///
    /// These field names are committed verbatim to the self-report digest via
    /// `ProviderSelfReport.digestInput()` and appear in `canonicalReport()` under
    /// the key `"preferenceTranscriptFields"`.  Any rename is a cryptographic
    /// breaking change caught by the identity assertion (same pattern as
    /// `schema3WireFieldNames`).
    public static let macTranscriptFields: [String] = [
        "preferredKind",
        "preferenceGeneration",
        "issuedAt",
        "lastCompletedHandoverGeneration",
        "issuingTeamIdentifier",
        "issuingBundleIdentifier",
        "issuingSigningClass",
    ]

    /// Length-prefixed canonical MAC input, covering all five record properties,
    /// which encode as the seven transcript fields listed above.
    ///
    /// All integer fields are encoded as UInt64 big-endian (CanonicalEncoder).
    /// String fields are UTF-8 bytes, length-prefixed.  The MAC covers every
    /// semantic field — no field is implicitly trusted outside the MAC boundary.
    public func macInput() -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(providerPreferenceDomain)  // domain first — MAC boundary label
        encoder.appendString(preferredKind.rawValue)
        encoder.appendUInt64(preferenceGeneration)
        encoder.appendUInt64(issuedAt)
        encoder.appendUInt64(lastCompletedHandoverGeneration)
        encoder.appendString(issuingIdentity.teamIdentifier)
        encoder.appendString(issuingIdentity.bundleIdentifier)
        encoder.appendString(issuingIdentity.signingClass.rawValue)
        return encoder.bytes
    }

    // MARK: MAC operations

    public func signing(installationRoot: [UInt8]) -> ProviderPreference {
        var copy = self
        copy.preferenceMAC = GrantHKDF.hmac(
            key: Self.preferenceKey(installationRoot: installationRoot),
            data: macInput()
        )
        return copy
    }

    public func verifyMAC(installationRoot: [UInt8]) -> Bool {
        guard preferenceMAC.count == FirstPartyAuthProtocol.macByteCount else { return false }
        let expected = GrantHKDF.hmac(
            key: Self.preferenceKey(installationRoot: installationRoot),
            data: macInput()
        )
        return FirstPartyAuthProtocol.constantTimeEquals(expected, preferenceMAC)
    }
}
