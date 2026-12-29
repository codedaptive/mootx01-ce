import PersistenceKit
import PersistenceKitSchemaMigrations

public enum GeometryNormalizationCapsule {
    public static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?
    ) async throws -> GeometryNormalizationReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        guard let maintainable = storage as? any StorageMaintenance else {
            return .noOp()
        }
        return try await maintainable.normalizeGeometry()
    }
}
