import Foundation
import AriaMCP
import ServingLib

extension DescriptorPublisher {

    /// The canonical JSON encoding of a schema-3 descriptor pair for file publication.
    ///
    /// Sorted keys, camelCase field names matching the schema-3 field list (23 keys),
    /// `descriptorMAC` as base64url-no-padding, generations and `providerReleaseGeneration`
    /// as DECIMAL STRINGS (spec 1.40.0 — a JSON number cannot carry UInt64 exactly),
    /// revision-range fields as integers (bounded, fit in JSON number precision),
    /// capabilities sorted, UUIDs in canonical string form.  Deterministic: one
    /// descriptor + vector pair, one byte string.
    ///
    /// It carries no estate path, root, key, lease secret, environment value, or
    /// Keychain account beyond the schema's own `authKeyIdentifier` constant
    /// — a property the tests assert against the serialized bytes.
    public static func encode(_ descriptor: FirstPartyDescriptor, vector: ProviderVersionVector) -> Data {
        let object: [String: Any] = [
            // Schema-2 fields (16)
            "schemaVersion": descriptor.schemaVersion,
            "providerIdentifier": descriptor.providerIdentifier,
            "serviceIdentifier": descriptor.serviceIdentifier,
            "endpoint": descriptor.endpoint,
            "authProtocol": descriptor.authProtocol,
            "authKeyIdentifier": descriptor.authKeyIdentifier,
            "publishedAt": NSNumber(value: descriptor.publishedAt),
            "instanceIdentifier": descriptor.instanceIdentifier.uuidString,
            "estateIdentifier": descriptor.estateIdentifier.uuidString,
            "binaryVersion": descriptor.binaryVersion,
            "contractRevision": descriptor.contractRevision,
            "mcpProtocolVersion": descriptor.mcpProtocolVersion,
            "capabilities": descriptor.capabilities.sorted(),
            "credentialGeneration": ProviderGenerations.wireEncode(descriptor.credentialGeneration),
            "descriptorGeneration": ProviderGenerations.wireEncode(descriptor.descriptorGeneration),
            "descriptorMAC": FirstPartyAuthProtocol.base64URLEncode(descriptor.descriptorMAC),
            // Schema-3 fields (7) — ProviderVersionVector wire fields.
            // providerReleaseGeneration as decimal string: UInt64, same spec as
            // credentialGeneration and descriptorGeneration (exact representation).
            "providerReleaseGeneration": ProviderGenerations.wireEncode(vector.providerReleaseGeneration),
            // Revision ranges are bounded integers that fit in JSON number precision
            // (< 2^53) for the foreseeable future, but are encoded via NSNumber so
            // they round-trip through JSONSerialization without loss.
            "managementRevisionMinimum": NSNumber(value: vector.managementRevisionMinimum),
            "managementRevisionMaximum": NSNumber(value: vector.managementRevisionMaximum),
            "dataPlaneRevisionMinimum": NSNumber(value: vector.dataPlaneRevisionMinimum),
            "dataPlaneRevisionMaximum": NSNumber(value: vector.dataPlaneRevisionMaximum),
            "estateSchemaMinimum": NSNumber(value: vector.estateSchemaMinimum),
            "estateSchemaMaximum": NSNumber(value: vector.estateSchemaMaximum),
        ]
        // .sortedKeys makes the byte string a total function of the values.
        return (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes])) ?? Data()
    }

    /// Decode a published schema-3 record into a `(FirstPartyDescriptor, ProviderVersionVector)` pair.
    ///
    /// Returns `nil` for anything malformed: wrong key set (including a schema-2
    /// 16-key record, which fails closed), wrong types, non-canonical generation
    /// spellings, or an undecodable MAC.  A record this reader cannot represent
    /// EXACTLY is a record it refuses.
    ///
    /// Schema-2 legacy records are NOT decoded through this path; use
    /// `ProviderVersionVector.isLegacyDescriptor` to classify them.
    public static func decode(_ data: Data) -> (descriptor: FirstPartyDescriptor, vector: ProviderVersionVector)? {
        guard let object = FirstPartyAuthProtocol.strictJSONObject(
            data, expected: fieldNames, maxBytes: 64 * 1024
        ) else { return nil }
        guard
            let schemaVersion = object["schemaVersion"] as? Int,
            let providerIdentifier = object["providerIdentifier"] as? String,
            let serviceIdentifier = object["serviceIdentifier"] as? String,
            let endpoint = object["endpoint"] as? String,
            let authProtocol = object["authProtocol"] as? String,
            let authKeyIdentifier = object["authKeyIdentifier"] as? String,
            let publishedAt = FirstPartyAuthProtocol.exactUInt64(object["publishedAt"]),
            let instanceRaw = object["instanceIdentifier"] as? String,
            let instanceIdentifier = UUID(uuidString: instanceRaw),
            let estateRaw = object["estateIdentifier"] as? String,
            let estateIdentifier = UUID(uuidString: estateRaw),
            let binaryVersion = object["binaryVersion"] as? String,
            let contractRevision = object["contractRevision"] as? Int,
            let mcpProtocolVersion = object["mcpProtocolVersion"] as? String,
            let capabilities = object["capabilities"] as? [String],
            let credentialRaw = object["credentialGeneration"] as? String,
            let credentialGeneration = ProviderGenerations.wireDecode(credentialRaw),
            let descriptorRaw = object["descriptorGeneration"] as? String,
            let descriptorGeneration = ProviderGenerations.wireDecode(descriptorRaw),
            let macRaw = object["descriptorMAC"] as? String,
            let descriptorMAC = FirstPartyAuthProtocol.base64URLDecode(macRaw)
        else { return nil }
        // Schema-3 vector fields.  providerReleaseGeneration is a decimal string
        // (same wire convention as generations).  Revision ranges are integers.
        guard
            let releaseGenRaw = object["providerReleaseGeneration"] as? String,
            let providerReleaseGeneration = ProviderGenerations.wireDecode(releaseGenRaw),
            let mgmtMin = FirstPartyAuthProtocol.exactUInt64(object["managementRevisionMinimum"]),
            let mgmtMax = FirstPartyAuthProtocol.exactUInt64(object["managementRevisionMaximum"]),
            let dpMin = FirstPartyAuthProtocol.exactUInt64(object["dataPlaneRevisionMinimum"]),
            let dpMax = FirstPartyAuthProtocol.exactUInt64(object["dataPlaneRevisionMaximum"]),
            let esMin = FirstPartyAuthProtocol.exactUInt64(object["estateSchemaMinimum"]),
            let esMax = FirstPartyAuthProtocol.exactUInt64(object["estateSchemaMaximum"])
        else { return nil }

        let descriptor = FirstPartyDescriptor(
            schemaVersion: schemaVersion,
            providerIdentifier: providerIdentifier,
            serviceIdentifier: serviceIdentifier,
            endpoint: endpoint,
            authProtocol: authProtocol,
            authKeyIdentifier: authKeyIdentifier,
            publishedAt: publishedAt,
            instanceIdentifier: instanceIdentifier,
            estateIdentifier: estateIdentifier,
            binaryVersion: binaryVersion,
            contractRevision: contractRevision,
            mcpProtocolVersion: mcpProtocolVersion,
            capabilities: capabilities,
            credentialGeneration: credentialGeneration,
            descriptorGeneration: descriptorGeneration,
            descriptorMAC: descriptorMAC
        )
        let vector = ProviderVersionVector(
            providerReleaseGeneration: providerReleaseGeneration,
            managementRevisionMinimum: mgmtMin,
            managementRevisionMaximum: mgmtMax,
            dataPlaneRevisionMinimum: dpMin,
            dataPlaneRevisionMaximum: dpMax,
            estateSchemaMinimum: esMin,
            estateSchemaMaximum: esMax,
            // migrationTargetSchema and capabilityRevisions are not in the wire
            // format; they default to nil / empty on decode.
            migrationTargetSchema: nil,
            capabilityRevisions: [:]
        )
        return (descriptor, vector)
    }
}
