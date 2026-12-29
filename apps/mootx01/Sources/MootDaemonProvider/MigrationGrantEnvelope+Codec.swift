import Foundation
import AriaMCP
import ServingLib

extension MigrationGrantEnvelope {

    /// The exact key set of a durable envelope record.
    private static let recordFields: Set<String> = [
        "grantIdentifier", "providerInstance", "candidateClass", "challengeIdentifier",
        "credentialGeneration", "providerGeneration", "descriptorGeneration",
        "issuedAt", "expiresAt", "bookmarkDigest", "bookmark", "escrowMarker", "grantMAC",
    ]

    /// Canonical JSON for the App Group envelope file (sorted keys, base64url
    /// byte fields, decimal-string integers). The bookmark bytes appear HERE
    /// and nowhere else.
    public func encoded() -> Data {
        let object: [String: Any] = [
            "grantIdentifier": grantIdentifier.uuidString,
            "providerInstance": providerInstance.uuidString,
            "candidateClass": candidateClass.rawValue,
            "challengeIdentifier": challengeIdentifier.uuidString,
            "credentialGeneration": ProviderGenerations.wireEncode(credentialGeneration),
            "providerGeneration": ProviderGenerations.wireEncode(providerGeneration),
            "descriptorGeneration": ProviderGenerations.wireEncode(descriptorGeneration),
            "issuedAt": ProviderGenerations.wireEncode(issuedAt),
            "expiresAt": ProviderGenerations.wireEncode(expiresAt),
            "bookmarkDigest": FirstPartyAuthProtocol.base64URLEncode(bookmarkDigestSHA256),
            "bookmark": FirstPartyAuthProtocol.base64URLEncode(bookmark),
            "escrowMarker": escrowMarker.rawValue,
            "grantMAC": FirstPartyAuthProtocol.base64URLEncode(grantMAC),
        ]
        return (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes])) ?? Data()
    }

    /// Decode a durable envelope. `nil` for anything malformed: wrong key
    /// set, wrong types, non-canonical spellings, or a record over the byte
    /// cap — the cap is judged BEFORE parsing.
    public static func decode(_ data: Data) -> MigrationGrantEnvelope? {
        guard let object = FirstPartyAuthProtocol.strictJSONObject(
            data, expected: recordFields, maxBytes: maxEnvelopeBytes
        ) else { return nil }
        guard
            let grantRaw = object["grantIdentifier"] as? String,
            let grantIdentifier = UUID(uuidString: grantRaw),
            let instanceRaw = object["providerInstance"] as? String,
            let providerInstance = UUID(uuidString: instanceRaw),
            let classRaw = object["candidateClass"] as? String,
            let candidateClass = EstateCandidateClass(rawValue: classRaw),
            let challengeRaw = object["challengeIdentifier"] as? String,
            let challengeIdentifier = UUID(uuidString: challengeRaw),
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
            let digestRaw = object["bookmarkDigest"] as? String,
            let bookmarkDigest = FirstPartyAuthProtocol.base64URLDecode(digestRaw),
            let bookmarkRaw = object["bookmark"] as? String,
            let bookmark = FirstPartyAuthProtocol.base64URLDecode(bookmarkRaw),
            let escrowRaw = object["escrowMarker"] as? String,
            let escrowMarker = EscrowMarker(rawValue: escrowRaw),
            let macRaw = object["grantMAC"] as? String,
            let grantMAC = FirstPartyAuthProtocol.base64URLDecode(macRaw)
        else { return nil }
        return MigrationGrantEnvelope(
            grantIdentifier: grantIdentifier, providerInstance: providerInstance,
            candidateClass: candidateClass, challengeIdentifier: challengeIdentifier,
            credentialGeneration: credentialGeneration,
            providerGeneration: providerGeneration,
            descriptorGeneration: descriptorGeneration,
            issuedAt: issuedAt, expiresAt: expiresAt,
            bookmarkDigestSHA256: bookmarkDigest, bookmark: bookmark,
            escrowMarker: escrowMarker, grantMAC: grantMAC
        )
    }
}
