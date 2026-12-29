// UpgradePostgreSQLEstateTests+Constants.swift
//
// The open's schema declaration and the `hlc_packed` column count shared by the
// upgrade PostgreSQL estate suite's files.

#if os(macOS)
import Foundation
import PersistenceKit

extension DrainClosesEstateTests.UpgradePostgreSQLEstateTests {
    /// The schema the following open declares. It is never migrated: the open
    /// reads the audit log, and the same declaration shape the audit layout tests
    /// use is enough for that.
    static let openSchema = SchemaDeclaration(
        kitID: "UpgradePostgreSQLEstate",
        version: 1,
        tables: [TableDeclaration(name: "upgrade_items", columns: [.text("label")], primaryKey: ["label"])])

    /// True when the audit table still carries the older `hlc_packed` column. The
    /// ladder must leave this at zero.
    static let hlcPackedCountSQL = """
        SELECT count(*)::text FROM information_schema.columns
         WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' AND column_name = 'hlc_packed'
        """
}
#endif
