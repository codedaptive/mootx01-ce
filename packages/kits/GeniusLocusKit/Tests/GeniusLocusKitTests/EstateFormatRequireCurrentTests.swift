// EstateFormatRequireCurrentTests.swift
//
// Pins the check-only format gate, `EstateFormatStore.requireCurrent()`, to its
// written contract (S-125, R-287). The check is a read. It never writes,
// stamps, migrates, normalizes or parks an estate, so every vector asserts two
// things: the typed outcome, and that the estate was left as it was.
//
// Typed vectors:
//   - current 1.19 is accepted;
//   - an initialized substrate whose GLK format is unregistered is refused as
//     `migrationRequired(current:)`. The substrate is a LocusKit estate, which
//     reads the format and never stamps it;
//   - a registered format table with no singleton row, and a registered
//     singleton with a noninteger component, are refused as `storage(reason:)`.
//     The reason text is not part of the contract, so these match the case only.
//   - a stored major or minor outside UInt32 (-1, 2^32) is refused as
//     `storage(reason:)` by both the reader, `readIfPresent()`, and the check.
//     The reason is matched on its "out of range" wording, which the contract names.
//   - a stored major or minor at UInt32 max (2^32 - 1) decodes exactly, and the
//     check then refuses it as `unsupported(found:current:)`.
//
// Non-writing proof, for every vector:
//   - the estate file and its `-wal` are compared by presence and bytes before
//     and after the call. The snapshot is taken after the fixture's writes, so
//     the connection and WAL already exist. The `-shm` is left out: it is
//     SQLite's WAL index, and any reader rewrites its read marks;
//   - a recording decorator over the real `Storage` and `RowStore` protocols
//     logs each call before it forwards it. Only read surfaces and
//     `openExisting` (the format declaration's registration: no DDL, no write)
//     are permitted. A write, a migrate, a transaction, or a touch of the blob, audit,
//     observer or dataset surfaces is a violation. A call the caller swallows
//     with `try?` is still logged.
//   The recorder conforms to `Storage` only. It does not expose
//   `StorageMaintenance`, so it never sees `performMaintenance()`, and a cast to
//   that protocol fails on it. The byte comparison supplements the recorder on
//   the paths it reaches. It is not a universal proof that no maintenance call
//   ran.
//
// The upgrade path and the reserve=12 foreign-geometry vector need the migration
// catalog and the raw SQLite C API, so they live in
// EstateFormatRequireCurrentMigrationTests.swift.
//
// The outcome types, the estate-file snapshot, the call log and the run
// helpers live in EstateFormatRequireCurrentTestsSupport.swift; the recording
// decorator in CallRecordingStorage.swift and CallRecordingRowStore.swift. The
// provision stamp-order suite lives in EstateFormatProvisionStampOrderTests.swift.

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import GeniusLocusKitTestSupport

// MARK: - Suite

@Suite("EstateFormatRequireCurrentTests", .scratchDirectory)
struct EstateFormatRequireCurrentTests {

    /// A fixed instant, so no test depends on the wall clock.
    private let now = Date(timeIntervalSince1970: 1_790_400_000)

    private let owner = OwnerCredentials(ownerIdentifier: "owner-estate-format-require-current")

    /// A plaintext SQLite estate at a fresh path in this test case's scratch
    /// directory. The caller makes its fixture writes, which open the connection,
    /// before the check runs.
    private func openSQLiteEstate(named name: String) throws -> (url: URL, storage: SQLiteStorage) {
        let url = TestScratch.directory.appendingPathComponent("\(name)-\(UUID().uuidString).sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        return (url, storage)
    }

    // MARK: - Typed vectors

    @Test("current 1.19 is accepted, and the check writes nothing")
    func currentFormatIsAccepted() async throws {
        let (url, storage) = try openSQLiteEstate(named: "rc-current")
        try await EstateFormatStore(storage: storage).stamp(.current, now: now)

        let run = await runCheck(storage, at: url)
        #expect(run.outcome == .accepted)
        run.expectNonWriting()
        await storage.close()
    }

    @Test(arguments: [
        (EstateFormatVersion.v1_18, EstateFormatError.migrationRequired(current: .current, cause: .formatStamp(stored: .v1_18, required: .current))),
        (EstateFormatVersion.v1_17, EstateFormatError.migrationRequired(current: .current, cause: .formatStamp(stored: .v1_17, required: .current))),
        (EstateFormatVersion.v1_10, EstateFormatError.migrationRequired(current: .current, cause: .formatStamp(stored: .v1_10, required: .current))),
        (EstateFormatVersion(major: 9, minor: 9), EstateFormatError.unsupported(found: EstateFormatVersion(major: 9, minor: 9), current: .current)),
    ])
    func unsupportedStampIsRefusedExactly(stamp: EstateFormatVersion, expected: EstateFormatError) async throws {
        let (url, storage) = try openSQLiteEstate(named: "rc-unsupported")
        try await EstateFormatStore(storage: storage).stamp(stamp, now: now)

        let run = await runCheck(storage, at: url)
        #expect(run.outcome == .refused(expected))
        run.expectNonWriting()
        await storage.close()
    }

    @Test("an initialized substrate whose GLK format is unregistered is refused as migration required, and the check writes nothing")
    func unregisteredFormatIsMigrationRequired() async throws {
        let (url, storage) = try openSQLiteEstate(named: "rc-unregistered")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)

        let run = await runCheck(storage, at: url)
        #expect(run.outcome == .refused(.migrationRequired(current: .current, cause: .unstamped)))
        run.expectNonWriting()
        await storage.close()
    }

    @Test("a registered format table with no singleton row is refused as a storage failure, and the check writes nothing")
    func missingSingletonIsStorageFailure() async throws {
        let (url, storage) = try openSQLiteEstate(named: "rc-missing")
        try await storage.migrate(to: EstateFormatStore.schemaDeclaration)

        let run = await runCheck(storage, at: url)
        #expect(run.outcome.isStorageRefusal, "a registered table with no singleton is a storage failure, got \(run.outcome)")
        run.expectNonWriting()
        await storage.close()
    }

    @Test("a registered singleton with a noninteger component is refused as a storage failure, and the check writes nothing",
          arguments: ["major", "minor"])
    func malformedComponentIsStorageFailure(column: String) async throws {
        let (url, storage) = try openSQLiteEstate(named: "rc-malformed")
        try await storage.migrate(to: EstateFormatStore.schemaDeclaration)
        // SQLite keeps a non-numeric text value in an INTEGER-affinity column as
        // text, so the malformed component is stored as written and read back as
        // text, not as an integer.
        var values: [String: TypedValue] = [
            "id": .text("estate-format"),
            "major": .int(1),
            "minor": .int(18),
            "updated_at": .timestamp(now),
        ]
        values[column] = .text("not-a-number")
        _ = try await storage.rowStore.upsert(
            table: "glk_estate_format", values: values, conflictColumns: ["id"])

        let run = await runCheck(storage, at: url)
        #expect(run.outcome.isStorageRefusal, "a noninteger \(column) is a storage failure, got \(run.outcome)")
        run.expectNonWriting()
        await storage.close()
    }

    /// Writes the singleton row through the declared row seam, with `component`
    /// set to the raw `value` and the other component at the current format. The
    /// integer is stored as written, so an out-of-range value reaches the reader.
    private func upsertFormatRow(_ storage: any Storage, setting component: String, to value: Int) async throws {
        var values: [String: TypedValue] = [
            "id": .text("estate-format"),
            "major": .int(Int64(EstateFormatVersion.current.major)),
            "minor": .int(Int64(EstateFormatVersion.current.minor)),
            "updated_at": .timestamp(now),
        ]
        values[component] = .int(Int64(value))
        _ = try await storage.rowStore.upsert(
            table: "glk_estate_format", values: values, conflictColumns: ["id"])
    }

    @Test("a stored component outside UInt32 is a storage failure naming the range, from the reader and from the check, and neither writes",
          arguments: ["major", "minor"], [-1, 4_294_967_296])
    func storedComponentOutsideU32IsStorageFailure(component: String, value: Int) async throws {
        let (url, storage) = try openSQLiteEstate(named: "rc-u32-outside")
        try await storage.migrate(to: EstateFormatStore.schemaDeclaration)
        try await upsertFormatRow(storage, setting: component, to: value)

        let read = await runRead(storage, at: url)
        read.expectNonWriting()
        #expect(read.outcome.isOutOfRangeStorage,
                "a stored \(component) of \(value) is a storage failure out of range, the reader returned \(read.outcome)")

        let gate = await runCheck(storage, at: url)
        gate.expectNonWriting()
        #expect(gate.outcome.isOutOfRangeStorage,
                "a stored \(component) of \(value) is a storage failure out of range, the check returned \(gate.outcome)")
        await storage.close()
    }

    /// The inclusive upper bound must decode before the gate rejects the
    /// unsupported version, so the range check must not classify it as malformed.
    @Test("a stored component at UInt32 max decodes exactly, and the check refuses it as unsupported, and neither writes",
          arguments: ["major", "minor"])
    func storedComponentAtU32MaxDecodesThenIsUnsupported(component: String) async throws {
        let (url, storage) = try openSQLiteEstate(named: "rc-u32-max")
        try await storage.migrate(to: EstateFormatStore.schemaDeclaration)
        try await upsertFormatRow(storage, setting: component, to: 4_294_967_295)
        let found = component == "major"
            ? EstateFormatVersion(major: 4_294_967_295, minor: EstateFormatVersion.current.minor)
            : EstateFormatVersion(major: EstateFormatVersion.current.major, minor: 4_294_967_295)

        let read = await runRead(storage, at: url)
        read.expectNonWriting()
        #expect(read.outcome == .decoded(found), "the reader must decode \(found) exactly, got \(read.outcome)")

        let gate = await runCheck(storage, at: url)
        gate.expectNonWriting()
        #expect(gate.outcome == .refused(.unsupported(found: found, current: .current)),
                "the check must refuse \(found) as unsupported, got \(gate.outcome)")
        await storage.close()
    }

}
