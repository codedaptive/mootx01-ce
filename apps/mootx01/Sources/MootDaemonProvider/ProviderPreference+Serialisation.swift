import Foundation
import AriaMCP
import ServingLib

extension ProviderPreference {

    // MARK: Serialisation

    /// The exact key set for on-disk JSON.  `strictJSONObject` enforces this —
    /// any extra key or missing key returns nil (fail-closed).
    private static let recordFields: Set<String> = [
        "preferredKind",
        "preferenceGeneration",
        "issuedAt",
        "lastCompletedHandoverGeneration",
        "issuingTeamIdentifier",
        "issuingBundleIdentifier",
        "issuingSigningClass",
        "preferenceMAC",
    ]

    /// Canonical sorted-key JSON for the durable record.
    ///
    /// Integer fields are decimal strings (UInt64 JSON number cannot be exact).
    /// `preferenceMAC` is base64url.  Sorted keys are required so the MAC
    /// covers a canonical representation.
    public func encoded() -> Data {
        let object: [String: Any] = [
            "preferredKind": preferredKind.rawValue,
            "preferenceGeneration": ProviderGenerations.wireEncode(preferenceGeneration),
            "issuedAt": ProviderGenerations.wireEncode(issuedAt),
            "lastCompletedHandoverGeneration": ProviderGenerations.wireEncode(
                lastCompletedHandoverGeneration),
            "issuingTeamIdentifier": issuingIdentity.teamIdentifier,
            "issuingBundleIdentifier": issuingIdentity.bundleIdentifier,
            "issuingSigningClass": issuingIdentity.signingClass.rawValue,
            "preferenceMAC": FirstPartyAuthProtocol.base64URLEncode(preferenceMAC),
        ]
        return (try? JSONSerialization.data(
            withJSONObject: object,
            options: [.sortedKeys, .withoutEscapingSlashes]
        )) ?? Data()
    }

    /// Decode a durable preference record.
    ///
    /// Returns `nil` for any malformed input — wrong key set, wrong types,
    /// non-UUID `preferredKind`, or non-decimal generation strings.  This is
    /// the outer decode; MAC verification is a separate step performed by the
    /// store (fail-closed: unverified bytes are decoded to check the domain
    /// before they are accepted as a preference).
    public static func decode(_ data: Data) -> ProviderPreference? {
        guard let object = FirstPartyAuthProtocol.strictJSONObject(
            data, expected: recordFields, maxBytes: 4 * 1024
        ) else { return nil }
        guard
            let kindRaw = object["preferredKind"] as? String,
            let preferredKind = ProviderKind(rawValue: kindRaw),
            let genRaw = object["preferenceGeneration"] as? String,
            let preferenceGeneration = ProviderGenerations.wireDecode(genRaw),
            let issuedRaw = object["issuedAt"] as? String,
            let issuedAt = ProviderGenerations.wireDecode(issuedRaw),
            let lastRaw = object["lastCompletedHandoverGeneration"] as? String,
            let lastCompleted = ProviderGenerations.wireDecode(lastRaw),
            let team = object["issuingTeamIdentifier"] as? String,
            let bundle = object["issuingBundleIdentifier"] as? String,
            let classRaw = object["issuingSigningClass"] as? String,
            let signingClass = SignedProcessIdentity.SigningClass(rawValue: classRaw),
            let macRaw = object["preferenceMAC"] as? String,
            let mac = FirstPartyAuthProtocol.base64URLDecode(macRaw)
        else { return nil }
        let identity = SigningIdentityDescriptor(
            teamIdentifier: team,
            bundleIdentifier: bundle,
            signingClass: signingClass
        )
        return ProviderPreference(
            preferredKind: preferredKind,
            preferenceGeneration: preferenceGeneration,
            issuingIdentity: identity,
            issuedAt: issuedAt,
            lastCompletedHandoverGeneration: lastCompleted,
            preferenceMAC: mac
        )
    }
}
