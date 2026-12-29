import GeniusLocusKit
import Foundation

public struct GLKMigrationPreparation: Sendable, Equatable {
    public let format: EstateFormatVersion
    public let migrated: Bool
    public let migrationState: String?
    /// Ids of the grant rows the 1.16 -> 1.17 grant wire-form hop left
    /// untouched (`GrantWireFormMigration.Report.unreadableIDs`). Those grants
    /// stay refused at read, so they fail closed, and the owner must re-issue
    /// them; the list is here so `mootx01 upgrade` can name them. Empty when
    /// the hop did not run (a fresh or current estate) or every row converted.
    public let grantUnreadableIDs: [String]

    public init(format: EstateFormatVersion, migrated: Bool, migrationState: String?,
                grantUnreadableIDs: [String] = []) {
        self.format = format
        self.migrated = migrated
        self.migrationState = migrationState
        self.grantUnreadableIDs = grantUnreadableIDs
    }
}
