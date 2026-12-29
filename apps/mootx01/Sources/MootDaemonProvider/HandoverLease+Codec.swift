import Foundation
import AriaMCP
import ServingLib

extension HandoverLease {

    /// The exact key set of a durable lease record.
    private static let recordFields: Set<String> = Set(transcriptFields).union(["leaseMAC"])

    /// Canonical JSON for the durable lease record (sorted keys, base64url
    /// byte fields, decimal-string integers). Carries no secret: the MAC key
    /// never appears, and the MAC itself proves nothing without K_install.
    public func encoded() -> Data {
        let object: [String: Any] = [
            "leaseIdentifier": leaseIdentifier.uuidString,
            "estateIdentifier": estateIdentifier.uuidString,
            "estateSchemaVersion": ProviderGenerations.wireEncode(estateSchemaVersion),
            "sourceInstance": sourceInstance.uuidString,
            "targetInstance": targetInstance.uuidString,
            "sourceIdentity": Self.encodeIdentity(sourceIdentity),
            "targetIdentity": Self.encodeIdentity(targetIdentity),
            "credentialGeneration": ProviderGenerations.wireEncode(credentialGeneration),
            "providerGeneration": ProviderGenerations.wireEncode(providerGeneration),
            "descriptorGeneration": ProviderGenerations.wireEncode(descriptorGeneration),
            "issuedAt": ProviderGenerations.wireEncode(issuedAt),
            "expiresAt": ProviderGenerations.wireEncode(expiresAt),
            "nonce": FirstPartyAuthProtocol.base64URLEncode(nonce),
            "leaseMAC": FirstPartyAuthProtocol.base64URLEncode(leaseMAC),
        ]
        return (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes])) ?? Data()
    }

    private static func encodeIdentity(_ identity: SigningIdentityDescriptor) -> [String: String] {
        [
            "teamIdentifier": identity.teamIdentifier,
            "bundleIdentifier": identity.bundleIdentifier,
            "signingClass": identity.signingClass.rawValue,
        ]
    }

    private static func decodeIdentity(_ value: Any?) -> SigningIdentityDescriptor? {
        guard let object = value as? [String: String],
              Set(object.keys) == ["teamIdentifier", "bundleIdentifier", "signingClass"],
              let team = object["teamIdentifier"],
              let bundle = object["bundleIdentifier"],
              let classRaw = object["signingClass"],
              let signingClass = SignedProcessIdentity.SigningClass(rawValue: classRaw)
        else { return nil }
        return SigningIdentityDescriptor(
            teamIdentifier: team, bundleIdentifier: bundle, signingClass: signingClass
        )
    }

    /// Decode a durable record. `nil` for anything malformed — wrong key set,
    /// wrong types, non-canonical spellings.
    public static func decode(_ data: Data) -> HandoverLease? {
        guard let object = FirstPartyAuthProtocol.strictJSONObject(
            data, expected: recordFields, maxBytes: 8 * 1024
        ) else { return nil }
        guard
            let leaseRaw = object["leaseIdentifier"] as? String,
            let leaseIdentifier = UUID(uuidString: leaseRaw),
            let estateRaw = object["estateIdentifier"] as? String,
            let estateIdentifier = UUID(uuidString: estateRaw),
            let schemaRaw = object["estateSchemaVersion"] as? String,
            let estateSchemaVersion = ProviderGenerations.wireDecode(schemaRaw),
            let sourceRaw = object["sourceInstance"] as? String,
            let sourceInstance = UUID(uuidString: sourceRaw),
            let targetRaw = object["targetInstance"] as? String,
            let targetInstance = UUID(uuidString: targetRaw),
            let sourceIdentity = decodeIdentity(object["sourceIdentity"]),
            let targetIdentity = decodeIdentity(object["targetIdentity"]),
            let credentialRaw = object["credentialGeneration"] as? String,
            let credentialGeneration = ProviderGenerations.wireDecode(credentialRaw),
            let providerRaw = object["providerGeneration"] as? String,
            let providerGeneration = ProviderGenerations.wireDecode(providerRaw),
            let descriptorRaw = object["descriptorGeneration"] as? String,
            let descriptorGeneration = ProviderGenerations.wireDecode(descriptorRaw),
            let issuedRaw = object["issuedAt"] as? String,
            let issuedAt = ProviderGenerations.wireDecode(issuedRaw),
            let expiresRaw = object["expiresAt"] as? String,
            let expiresAt = ProviderGenerations.wireDecode(expiresRaw),
            let nonceRaw = object["nonce"] as? String,
            let nonce = FirstPartyAuthProtocol.base64URLDecode(nonceRaw),
            let macRaw = object["leaseMAC"] as? String,
            let leaseMAC = FirstPartyAuthProtocol.base64URLDecode(macRaw)
        else { return nil }
        return HandoverLease(
            leaseIdentifier: leaseIdentifier, estateIdentifier: estateIdentifier,
            estateSchemaVersion: estateSchemaVersion,
            sourceInstance: sourceInstance, targetInstance: targetInstance,
            sourceIdentity: sourceIdentity, targetIdentity: targetIdentity,
            credentialGeneration: credentialGeneration,
            providerGeneration: providerGeneration,
            descriptorGeneration: descriptorGeneration,
            issuedAt: issuedAt, expiresAt: expiresAt,
            nonce: nonce, leaseMAC: leaseMAC
        )
    }
}
