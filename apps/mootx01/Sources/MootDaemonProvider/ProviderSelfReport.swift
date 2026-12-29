import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

/// The canonical self-report both shells must emit IDENTICALLY.
public enum ProviderSelfReport {

    /// The generation wire-encoding identifier reported and digested.
    /// Generations travel as decimal strings everywhere (spec 1.40.0).
    public static let generationEncoding = "uint64-decimal-string"

    public static func digestInput() -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString("mootx01-daemon-provider-module-v1")
        encoder.appendString(ServingProfile.mootx01.providerIdentifier)
        encoder.appendString(ServingProfile.mootx01.serviceIdentifier)
        encoder.appendString(ServingProfile.mootx01.endpoint)
        encoder.appendString(FirstPartyAuthProtocol.authProtocolIdentifier)
        encoder.appendString(ServingProfile.mootx01.authKeyIdentifier)
        encoder.appendUInt64(UInt64(bitPattern: Int64(FirstPartyAuthProtocol.descriptorSchemaVersion)))
        encoder.appendUInt64(UInt64(bitPattern: Int64(FirstPartyAuthProtocol.contractRevision)))
        encoder.appendString(FirstPartyAuthProtocol.mcpProtocolVersion)
        encoder.appendString(ServingProfile.mootx01.keychainService)
        encoder.appendString(ServingProfile.mootx01.keychainAccount)
        encoder.appendString(GenerationStore.formatIdentifier)
        encoder.appendString(generationEncoding)
        for state in ProviderArbiterState.allWireEncodings {
            encoder.appendString(state)
        }
        encoder.appendUInt64(UInt64(HandoverStep.allCases.count))
        for field in HandoverLease.transcriptFields {
            encoder.appendString(field)
        }
        encoder.appendString(HandoverLease.leaseDomain)
        // Migration tail: the estate-convergence contract.
        encoder.appendString(MigrationGrantEnvelope.grantDomain)
        encoder.appendString(MigrationReceipt.receiptDomain)
        for encoding in CensusDisposition.allWireEncodings {
            encoder.appendString(encoding)
        }
        for encoding in MigrationStep.allWireEncodings {
            encoder.appendString(encoding)
        }
        encoder.appendUInt64(ServingLib.ProviderVersionVector.current.providerReleaseGeneration)
        for fieldName in schema3WireFieldNames {
            encoder.appendString(fieldName)
        }
        // Preference tail: the durable provider preference contract. The MAC
        // domain constant commits the preference key-derivation domain to the
        // module digest. The 7 MAC transcript field names are committed the same
        // way as schema3WireFieldNames; any rename is a cryptographic breaking
        // change caught here by the identity assertion.
        // ORDERING IS FROZEN: later additions append after these entries.
        encoder.appendString(providerPreferenceDomain)
        for fieldName in ProviderPreference.macTranscriptFields {
            encoder.appendString(fieldName)
        }
        return encoder.bytes
    }

    /// The 7 schema-3 wire field names, in the same fixed lexicographic order
    /// they appear in `DescriptorPublisher.encode`.  Committed to the digest so
    /// any rename is a breaking change caught by the identity assertion.
    ///
    /// Order is lexicographic (matching JSON sorted-key output) and FROZEN.
    static let schema3WireFieldNames: [String] = [
        "dataPlaneRevisionMaximum",
        "dataPlaneRevisionMinimum",
        "estateSchemaMaximum",
        "estateSchemaMinimum",
        "managementRevisionMaximum",
        "managementRevisionMinimum",
        "providerReleaseGeneration",
    ]

    public static func moduleDigest() -> String {
        SHA256.hash(digestInput())
            .map { String(format: "%02x", $0) }.joined()
    }

    /// The full self-report as canonical sorted-key JSON (one line, UTF-8):
    /// module digest, identifiers, schema/revision/protocol constants,
    /// generation encoding, arbiter encodings, handover/lease format, the
    /// lease domain, the provider release generation, the schema-3 wire field
    /// names, and the preference MAC domain. Deterministic byte-for-byte — the
    /// live proof diffs the two shells' outputs directly.
    public static func canonicalReport() -> String {
        let object: [String: Any] = [
            "arbiterStates": ProviderArbiterState.allWireEncodings,
            "authKeyIdentifier": ServingProfile.mootx01.authKeyIdentifier,
            "authProtocol": FirstPartyAuthProtocol.authProtocolIdentifier,
            "contractRevision": FirstPartyAuthProtocol.contractRevision,
            "descriptorSchemaVersion": FirstPartyAuthProtocol.descriptorSchemaVersion,
            "endpoint": ServingProfile.mootx01.endpoint,
            "censusDispositions": CensusDisposition.allWireEncodings,
            "generationEncoding": generationEncoding,
            "generationFormat": GenerationStore.formatIdentifier,
            "grantDomain": MigrationGrantEnvelope.grantDomain,
            "handoverStepCount": HandoverStep.allCases.count,
            "keychainAccount": ServingProfile.mootx01.keychainAccount,
            "keychainService": ServingProfile.mootx01.keychainService,
            "leaseDomain": HandoverLease.leaseDomain,
            "leaseTranscriptFields": HandoverLease.transcriptFields,
            "mcpProtocolVersion": FirstPartyAuthProtocol.mcpProtocolVersion,
            "migrationSteps": MigrationStep.allWireEncodings,
            "moduleDigest": moduleDigest(),
            "providerIdentifier": ServingProfile.mootx01.providerIdentifier,
            "receiptDomain": MigrationReceipt.receiptDomain,
            "serviceIdentifier": ServingProfile.mootx01.serviceIdentifier,
            "providerReleaseGeneration": ServingLib.ProviderVersionVector.current.providerReleaseGeneration,
            "schema3WireFieldNames": schema3WireFieldNames,
            // Durable provider preference contract.
            // The preference domain constant and the MAC transcript field names
            // are both committed to the self-report — a domain rename or field
            // rename is a cryptographic breaking change caught by the identity
            // assertion (same pattern as leaseDomain/grantDomain/schema3WireFieldNames).
            "preferenceDomain": providerPreferenceDomain,
            "preferenceTranscriptFields": ProviderPreference.macTranscriptFields,
        ]
        guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes]) else {
            // Unreachable for a literal dictionary of strings and arrays;
            // an empty report would fail the identity assertion loudly.
            return ""
        }
        return String(decoding: data, as: UTF8.self)
    }
}
