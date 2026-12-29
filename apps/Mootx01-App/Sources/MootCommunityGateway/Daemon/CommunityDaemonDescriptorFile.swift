import AriaMCPWire
import ServingLib
import Foundation

#if os(macOS)
/// Strict reader for the daemon's schema-3 descriptor and version-vector companion.
///
/// The daemon encodes generations as decimal strings and its MAC as base64url,
/// so synthesized `Codable` is intentionally not used here. A malformed or
/// widened record is rejected before authentication or network traffic.
public enum CommunityDaemonDescriptorFile {
    private static let maximumBytes = 64 * 1024
    private static let fieldNames: Set<String> = [
        "schemaVersion", "providerIdentifier", "serviceIdentifier", "endpoint",
        "authProtocol", "authKeyIdentifier", "publishedAt", "instanceIdentifier",
        "estateIdentifier", "binaryVersion", "contractRevision", "mcpProtocolVersion",
        "capabilities", "credentialGeneration", "descriptorGeneration", "descriptorMAC",
        "providerReleaseGeneration", "managementRevisionMinimum", "managementRevisionMaximum",
        "dataPlaneRevisionMinimum", "dataPlaneRevisionMaximum",
        "estateSchemaMinimum", "estateSchemaMaximum",
    ]

    public enum ReadError: Error, Sendable, Equatable {
        case oversized
        case malformed
    }

    public static func load(from url: URL) throws -> (DaemonDescriptor, ProviderVersionVector?)? {
        guard FileManager.default.fileExists(atPath: url.path) else { return nil }
        let attributes = try FileManager.default.attributesOfItem(atPath: url.path)
        if let size = attributes[.size] as? NSNumber,
           size.intValue > maximumBytes {
            throw ReadError.oversized
        }
        let data = try Data(contentsOf: url, options: [.mappedIfSafe])
        guard data.count <= maximumBytes else { throw ReadError.oversized }
        guard let pair = decodePair(data) else { throw ReadError.malformed }
        return pair
    }

    public static func decode(_ data: Data) -> DaemonDescriptor? {
        decodePair(data)?.0
    }

    public static func decodePair(
        _ data: Data
    ) -> (DaemonDescriptor, ProviderVersionVector)? {
        guard data.count <= maximumBytes,
              let object = FirstPartyAuthProtocol.strictJSONObject(
                data, expected: fieldNames, maxBytes: maximumBytes
              ),
              let schemaVersion = object["schemaVersion"] as? Int,
              let providerIdentifier = object["providerIdentifier"] as? String,
              let serviceIdentifier = object["serviceIdentifier"] as? String,
              let endpointRaw = object["endpoint"] as? String,
              let endpoint = URL(string: endpointRaw),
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
              let capabilityRaw = object["capabilities"] as? [String],
              let credentialRaw = object["credentialGeneration"] as? String,
              let credentialGeneration = exactGeneration(credentialRaw),
              let descriptorRaw = object["descriptorGeneration"] as? String,
              let descriptorGeneration = exactGeneration(descriptorRaw),
              let macRaw = object["descriptorMAC"] as? String,
              let descriptorMAC = FirstPartyAuthProtocol.base64URLDecode(macRaw),
              descriptorMAC.count == FirstPartyAuthProtocol.macByteCount,
              let releaseRaw = object["providerReleaseGeneration"] as? String,
              let providerReleaseGeneration = exactGeneration(releaseRaw),
              let managementMinimum = FirstPartyAuthProtocol.exactUInt64(object["managementRevisionMinimum"]),
              let managementMaximum = FirstPartyAuthProtocol.exactUInt64(object["managementRevisionMaximum"]),
              let dataPlaneMinimum = FirstPartyAuthProtocol.exactUInt64(object["dataPlaneRevisionMinimum"]),
              let dataPlaneMaximum = FirstPartyAuthProtocol.exactUInt64(object["dataPlaneRevisionMaximum"]),
              let estateMinimum = FirstPartyAuthProtocol.exactUInt64(object["estateSchemaMinimum"]),
              let estateMaximum = FirstPartyAuthProtocol.exactUInt64(object["estateSchemaMaximum"]) else {
            return nil
        }

        let capabilities = capabilityRaw.compactMap(DaemonCapability.init(rawValue:))
        guard capabilities.count == capabilityRaw.count,
              Set(capabilityRaw).count == capabilityRaw.count else {
            return nil
        }

        return (DaemonDescriptor(
            schemaVersion: schemaVersion,
            providerIdentifier: providerIdentifier,
            serviceIdentifier: serviceIdentifier,
            instanceIdentifier: instanceIdentifier,
            estateIdentifier: estateIdentifier,
            binaryVersion: binaryVersion,
            contractRevision: contractRevision,
            mcpProtocolVersion: mcpProtocolVersion,
            endpoint: endpoint,
            capabilities: Set(capabilities),
            authProtocol: authProtocol,
            authKeyIdentifier: authKeyIdentifier,
            publishedAt: publishedAt,
            credentialGeneration: credentialGeneration,
            descriptorGeneration: descriptorGeneration,
            descriptorMAC: descriptorMAC
        ), ProviderVersionVector(
            providerReleaseGeneration: providerReleaseGeneration,
            managementRevisionMinimum: managementMinimum,
            managementRevisionMaximum: managementMaximum,
            dataPlaneRevisionMinimum: dataPlaneMinimum,
            dataPlaneRevisionMaximum: dataPlaneMaximum,
            estateSchemaMinimum: estateMinimum,
            estateSchemaMaximum: estateMaximum,
            migrationTargetSchema: nil,
            capabilityRevisions: [:]
        ))
    }

    private static func exactGeneration(_ value: String) -> UInt64? {
        guard !value.isEmpty,
              value == "0" || !value.hasPrefix("0"),
              value.allSatisfy(\.isNumber) else { return nil }
        return UInt64(value)
    }
}
#endif
