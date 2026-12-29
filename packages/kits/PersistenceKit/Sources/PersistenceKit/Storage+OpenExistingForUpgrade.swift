public extension Storage {
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        throw StorageError.featureGated(feature: "openExistingForUpgrade")
    }
}
