import PersistenceKit
import PersistenceKitSchemaMigrations

/// Record `component` at its frozen split version in a store that already holds its
/// tables under a profile's kit ID, changing no table and no index. The caller passes
/// the frozen copy, or the live declaration of a component the split does not have.
///
/// PersistenceKit refuses a kit with no ledger row whose declared tables are
/// present, so the declaration sent here names none. The caller must first have
/// brought those tables to the layout `component` declares: this checks nothing.
func bootstrapComponentLedger(
    _ storage: any Storage, _ component: SchemaDeclaration, admission: SchemaUpgradeAdmission
) async throws {
    try await migrateSchema(
        of: storage,
        to: SchemaDeclaration(kitID: component.kitID, version: component.version, tables: []),
        admission: admission)
}
