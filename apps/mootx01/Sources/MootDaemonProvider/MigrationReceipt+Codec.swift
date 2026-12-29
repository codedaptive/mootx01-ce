import Foundation
import AriaMCP
import ServingLib

extension MigrationReceipt {

    /// The exact key set of a durable receipt record.
    private static let recordFields: Set<String> = [
        "transactionIdentifier", "state", "sourceClass",
        "sourceDigest", "destinationDigest", "estateIdentifier", "schemaVersion",
        "keyTransition", "credentialGeneration", "providerGeneration",
        "descriptorGeneration", "grantDigest", "backupDigest",
        "staleAccepted", "stagedAt", "finalizedAt", "receiptMAC",
    ]

    /// Canonical JSON. `staleAccepted` is a GENUINE JSON boolean.
    public func encoded() -> Data {
        let object: [String: Any] = [
            "transactionIdentifier": transactionIdentifier.uuidString,
            "state": state.rawValue,
            "sourceClass": sourceClass.rawValue,
            "sourceDigest": sourceDigestHex,
            "destinationDigest": destinationDigestHex,
            "estateIdentifier": estateIdentifier.uuidString,
            "schemaVersion": ProviderGenerations.wireEncode(schemaVersion),
            "keyTransition": keyTransition.rawValue,
            "credentialGeneration": ProviderGenerations.wireEncode(credentialGeneration),
            "providerGeneration": ProviderGenerations.wireEncode(providerGeneration),
            "descriptorGeneration": ProviderGenerations.wireEncode(descriptorGeneration),
            "grantDigest": grantDigestHex,
            "backupDigest": backupDigestHex,
            "staleAccepted": staleAccepted,
            "stagedAt": ProviderGenerations.wireEncode(stagedAt),
            "finalizedAt": ProviderGenerations.wireEncode(finalizedAt),
            "receiptMAC": FirstPartyAuthProtocol.base64URLEncode(receiptMAC),
        ]
        return (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes])) ?? Data()
    }

    /// Decode a durable receipt. `nil` for anything malformed.
    public static func decode(_ data: Data) -> MigrationReceipt? {
        guard let object = FirstPartyAuthProtocol.strictJSONObject(
            data, expected: recordFields, maxBytes: 8 * 1024
        ) else { return nil }
        guard
            let transactionRaw = object["transactionIdentifier"] as? String,
            let transactionIdentifier = UUID(uuidString: transactionRaw),
            let stateRaw = object["state"] as? String,
            let state = State(rawValue: stateRaw),
            let classRaw = object["sourceClass"] as? String,
            let sourceClass = EstateCandidateClass(rawValue: classRaw),
            let sourceDigest = object["sourceDigest"] as? String,
            let destinationDigest = object["destinationDigest"] as? String,
            let estateRaw = object["estateIdentifier"] as? String,
            let estateIdentifier = UUID(uuidString: estateRaw),
            let schemaRaw = object["schemaVersion"] as? String,
            let schemaVersion = ProviderGenerations.wireDecode(schemaRaw),
            let keyRaw = object["keyTransition"] as? String,
            let keyTransition = KeyTransition(rawValue: keyRaw),
            let credentialRaw = object["credentialGeneration"] as? String,
            let credentialGeneration = ProviderGenerations.wireDecode(credentialRaw),
            let providerRaw = object["providerGeneration"] as? String,
            let providerGeneration = ProviderGenerations.wireDecode(providerRaw),
            let descriptorRaw = object["descriptorGeneration"] as? String,
            let descriptorGeneration = ProviderGenerations.wireDecode(descriptorRaw),
            let grantDigest = object["grantDigest"] as? String,
            let backupDigest = object["backupDigest"] as? String,
            let staleAccepted = object["staleAccepted"] as? Bool,
            let stagedRaw = object["stagedAt"] as? String,
            let stagedAt = ProviderGenerations.wireDecode(stagedRaw),
            let finalizedRaw = object["finalizedAt"] as? String,
            let finalizedAt = ProviderGenerations.wireDecode(finalizedRaw),
            let macRaw = object["receiptMAC"] as? String,
            let receiptMAC = FirstPartyAuthProtocol.base64URLDecode(macRaw)
        else { return nil }
        return MigrationReceipt(
            transactionIdentifier: transactionIdentifier, state: state,
            sourceClass: sourceClass,
            sourceDigestHex: sourceDigest, destinationDigestHex: destinationDigest,
            estateIdentifier: estateIdentifier, schemaVersion: schemaVersion,
            keyTransition: keyTransition,
            credentialGeneration: credentialGeneration,
            providerGeneration: providerGeneration,
            descriptorGeneration: descriptorGeneration,
            grantDigestHex: grantDigest, backupDigestHex: backupDigest,
            staleAccepted: staleAccepted, stagedAt: stagedAt, finalizedAt: finalizedAt,
            receiptMAC: receiptMAC
        )
    }
}
