import Foundation
import SubstrateKernel

public struct ProviderVersionVector: Sendable, Equatable {
    public let providerReleaseGeneration: UInt64
    public let managementRevisionMinimum: UInt64
    public let managementRevisionMaximum: UInt64
    public let dataPlaneRevisionMinimum: UInt64
    public let dataPlaneRevisionMaximum: UInt64
    public let estateSchemaMinimum: UInt64
    public let estateSchemaMaximum: UInt64
    public let migrationTargetSchema: UInt64?
    public let capabilityRevisions: [String: UInt64]

    public init(
        providerReleaseGeneration: UInt64,
        managementRevisionMinimum: UInt64,
        managementRevisionMaximum: UInt64,
        dataPlaneRevisionMinimum: UInt64,
        dataPlaneRevisionMaximum: UInt64,
        estateSchemaMinimum: UInt64,
        estateSchemaMaximum: UInt64,
        migrationTargetSchema: UInt64?,
        capabilityRevisions: [String: UInt64]
    ) {
        self.providerReleaseGeneration = providerReleaseGeneration
        self.managementRevisionMinimum = managementRevisionMinimum
        self.managementRevisionMaximum = managementRevisionMaximum
        self.dataPlaneRevisionMinimum = dataPlaneRevisionMinimum
        self.dataPlaneRevisionMaximum = dataPlaneRevisionMaximum
        self.estateSchemaMinimum = estateSchemaMinimum
        self.estateSchemaMaximum = estateSchemaMaximum
        self.migrationTargetSchema = migrationTargetSchema
        self.capabilityRevisions = capabilityRevisions
    }

    public var hasEncodableFieldWidths: Bool {
        capabilityRevisions.count <= Int(UInt32.max)
    }

    public func appendWire1Fields(_ encoder: inout CanonicalEncoder) {
        encoder.appendUInt64(providerReleaseGeneration)
        encoder.appendUInt64(managementRevisionMinimum)
        encoder.appendUInt64(managementRevisionMaximum)
        encoder.appendUInt64(dataPlaneRevisionMinimum)
        encoder.appendUInt64(dataPlaneRevisionMaximum)
        encoder.appendUInt64(estateSchemaMinimum)
        encoder.appendUInt64(estateSchemaMaximum)
    }

    public static func schema3MAC(
        descriptor: FirstPartyDescriptor,
        vector: Self,
        installationRoot: [UInt8],
        profile: ServingProfile
    ) -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendBytes(descriptor.macInput(profile: profile))
        vector.appendWire1Fields(&encoder)
        return GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: installationRoot, profile: profile),
            data: encoder.bytes
        )
    }

    public static func verifySchema3MAC(
        descriptor: FirstPartyDescriptor,
        vector: Self,
        installationRoot: [UInt8],
        profile: ServingProfile
    ) -> Bool {
        guard descriptor.hasEncodableFieldWidths,
              descriptor.descriptorMAC.count == FirstPartyAuthProtocol.macByteCount,
              vector.hasEncodableFieldWidths else { return false }
        return FirstPartyAuthProtocol.constantTimeEquals(
            schema3MAC(
                descriptor: descriptor,
                vector: vector,
                installationRoot: installationRoot,
                profile: profile
            ),
            descriptor.descriptorMAC
        )
    }
}
