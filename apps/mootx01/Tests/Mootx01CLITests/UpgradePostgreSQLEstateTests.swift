// UpgradePostgreSQLEstateTests.swift
//
// `mootx01 upgrade --backfill-only --db <name>` on an estate whose backend is
// PostgreSQL (pg-estate-reopen, the Swift port; the Rust twin runs the same
// three cases against PERSISTENCEKIT_PG_URL).
//
// Before any step opens the PostgreSQL estate, the estate-only sequence runs two
// steps in this order, inside the resident-daemon quiesce:
//
// 1. The audit layout ladder (MOOTX01_CLI_SPEC § 5.5): `PostgreSQLStorage.auditLayoutLadder()` applied
//    through `migrate(to:)`. It prints nothing on success. On failure it prints
//    `  ✗ PostgreSQL audit layout ladder failed: <error>`.
// 2. The legacy-schema archive (MOOTX01_CLI_SPEC § 5.5): `PostgreSQLStorage.archiveEstateIDSchemas()`. It deletes
//    nothing. With N >= 1 relations moved it prints a header line, then one line
//    per moved relation in the order the helper returns them. With nothing to move
//    it prints nothing.
//
// The helper returns every relation it renames, key indexes included, because an
// index is renamed with the others before the table moves. A `pk_` table with a
// primary key therefore counts as two relations, and both are listed.
//
// The estate is registered through the catalog with a PostgreSQL backend and
// selected by name, the way a PostgreSQL estate reaches `mootx01 upgrade`. A
// transient `<dir>/<name>` attach is SQLite-only and is not used here.
//
// Each test carries `.freshPostgreSQLDatabase` (PersistenceKit's test support),
// which settles the case before its body runs: with POSTGRES_TEST_URL set it
// creates a database of the case's own and drops it afterwards; unset or empty,
// the case fails when POSTGRES_TEST_REQUIRED is exactly 1 and is otherwise
// cancelled as a recorded skip. The body therefore always sees a URL, read
// through `PostgreSQLTestDatabase.url`.
//
// The catalog's configuration directory is one process-wide value, so this suite
// nests inside `DrainClosesEstateTests`, whose `.serialized` trait is recursive.
// No other suite swaps the value while these run.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("mootx01 upgrade on a PostgreSQL estate", .serialized)
struct UpgradePostgreSQLEstateTests {

    // MARK: - Tests

    /// (a) The ladder converts a Swift-layout `_storagekit_audit` during
    /// `mootx01 upgrade`, and the following open reads the converted rows. A later
    /// append sorts after them. The reopen at the end is case (d): a close, a new
    /// storage, and a read of what was written, all on the converted estate.
    @Test(.freshPostgreSQLDatabase)
    func upgradeConvertsPackedAuditTableAndTheFollowingOpenReadsItsRows() async throws {
        let url = try #require(PostgreSQLTestDatabase.url, "the case lacks .freshPostgreSQLDatabase")
        let legacy = Self.legacyEvent()
        try await Self.createPackedLayoutTable(url)
        try await Self.insertPackedLayoutRow(url, legacy)

        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try Self.registerEstate(url, in: scratch)

        let outcome = try await Self.runUpgrade(try Self.backfillCommand(), sinkDirectory: scratch.root)
        #expect(outcome.exit == nil, "the upgrade must succeed; it exited with \(String(describing: outcome.exit))")
        #expect(!outcome.stdout.contains("PostgreSQL audit layout ladder failed"),
                "a successful ladder prints nothing; stdout was: \(outcome.stdout)")
        #expect(try await PostgreSQLTestDatabase.strings(Self.hlcPackedCountSQL, in: url) == ["0"],
                "the ladder must convert the table: no hlc_packed column may remain")

        // The following open succeeds and reads the converted row back field for field.
        let readBack = try await Self.withOpenStorage(url) { storage in
            let events = try await storage.auditLog.eventsForRow(legacy.rowId)
            return Self.fields(events)
        }
        #expect(readBack == Self.fields([legacy]), "the converted row must read back field for field")

        // A later write sorts after the converted row.
        let later = AuditEvent(
            estateUuid: legacy.estateUuid, rowId: legacy.rowId,
            hlc: HLC(physicalTime: 1_000_000_000_124, logicalCount: 0, nodeID: 1),
            verb: legacy.verb, beforeBitmaps: legacy.beforeBitmaps, afterBitmaps: legacy.afterBitmaps,
            beforeLatticeAnchor: legacy.beforeLatticeAnchor, afterLatticeAnchor: legacy.afterLatticeAnchor,
            actor: "converted-layout-row", reason: nil)
        try await Self.withOpenStorage(url) { storage in
            try await storage.auditLog.append(later)
        }

        // (d) Reopen: the rows written before and after the close are all there, in order.
        try await Self.withOpenStorage(url) { storage in
            let rowEvents = try await storage.auditLog.eventsForRow(legacy.rowId)
            let after = try await storage.auditLog.iterate(after: legacy.hlc, rowID: nil, limit: 10)
            #expect(Self.fields(rowEvents) == Self.fields([legacy, later]),
                    "after a reopen the row holds the converted event, then the later one")
            #expect(Self.fields(after) == Self.fields([later]),
                    "iterate after the converted event returns the later event only")
        }
    }
}
}
#endif
