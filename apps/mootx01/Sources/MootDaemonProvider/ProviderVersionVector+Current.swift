import ServingLib

extension ProviderVersionVector {

    public static let current = ProviderVersionVector(
        providerReleaseGeneration: 1,
        managementRevisionMinimum: 1,
        managementRevisionMaximum: 1,
        dataPlaneRevisionMinimum: 2,
        dataPlaneRevisionMaximum: 2,
        estateSchemaMinimum: 1,
        estateSchemaMaximum: 1,
        migrationTargetSchema: nil,
        capabilityRevisions: [:]
    )
}
