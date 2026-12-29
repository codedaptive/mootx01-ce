// FormatStampText.swift
//
// The refusal texts the format-stamp checks expect.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

/// The texts a refusal prints. Each is built from GeniusLocusKit's own error descriptions.
enum FormatStampText {

    static var upgradeRequired: String {
        GLKMigrationCatalogError.migrationRequired(
            cause: .formatStamp(stored: FormatStampFixture.olderVersion, required: .current)
        ).description
    }

    /// The chain text for a stamp above the runtime.
    static func unsupportedFuture(_ found: EstateFormatVersion) -> String {
        GLKMigrationCatalogError.unsupportedFuture(found: found, current: .current).description
    }

    /// The whole stderr line a served refusal prints for the estate's database.
    static func servedLine(_ record: EstateRecord, chain: String) -> String {
        "mootx01 serve fatal: cannot open SQLite estate at \"\(record.databaseURL.path)\": \(chain)"
    }

    /// The description `ServeMounts.open` throws for the estate's database.
    static func mountDescription(_ record: EstateRecord, chain: String) -> String {
        "cannot open SQLite estate at \"\(record.databaseURL.path)\": \(chain)"
    }

    /// The stderr line a serve prints for an error that is not a stamp refusal: the
    /// catalog's refusal of the `--db` estate, which is printed with the error's own text.
    static func fatalLine(_ error: any Error) -> String {
        "mootx01 serve fatal: \(error)"
    }

    /// The stderr line a serve prints when the served estate's at-rest posture does not
    /// resolve (`ServeCommand.resolveServedPosture`).
    static func postureLine(_ error: any Error) -> String {
        "mootx01 serve fatal: estate encryption posture unavailable: \(error)"
    }
}

#endif
