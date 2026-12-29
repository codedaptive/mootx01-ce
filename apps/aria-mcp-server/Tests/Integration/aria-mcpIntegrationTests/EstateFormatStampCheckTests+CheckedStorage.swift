import Testing
import Foundation
import PersistenceKit
import LocusKit
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
@testable import aria_mcp

extension EstateFormatStampCheckTests {
    private static let checkedStorageOwner = OwnerCredentials(ownerIdentifier: "aria-mcp-owner")
    private static let checkedStorageStampTime = Date(timeIntervalSince1970: 0)

    @Test func olderStampIsRefusedAndTheFilesAreUnchanged() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = try await Self.makeEstate(in: directory, stamp: Self.older)
        let before = try Self.snapshot(in: directory)

        await #expect(throws: EstateFormatError.migrationRequired(
            current: .current, cause: .formatStamp(stored: Self.older, required: .current))) {
            try await Self.composeAndClose(databaseURL: url)
        }
        let after = try Self.snapshot(in: directory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }

    @Test func belowFloorStampIsRefusedAndTheFilesAreUnchanged() async throws {
        #expect(GLKMigrationCatalog.compiledFloor == .v1_0)
        let stamp = EstateFormatVersion(major: 0, minor: 9)
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = try await Self.makeEstate(in: directory, stamp: stamp)
        let before = try Self.snapshot(in: directory)
        do {
            try await Self.composeAndClose(databaseURL: url)
            Issue.record("a below-floor stamp must be refused")
        } catch let error as EstateFormatError {
            #expect(error == .belowCompiledFloor(found: stamp, floor: .v1_0))
            #expect(error.description == "estate format 0.9 is below this build's compiled migration floor 1.0")
        }
        let after = try Self.snapshot(in: directory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }

    @Test func newerStampIsRefusedAndTheFilesAreUnchanged() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = try await Self.makeEstate(in: directory, stamp: Self.newer)
        let before = try Self.snapshot(in: directory)

        await #expect(throws: EstateFormatError.unsupported(found: Self.newer, current: .current)) {
            try await Self.composeAndClose(databaseURL: url)
        }
        let after = try Self.snapshot(in: directory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }

    @Test func unstampedInitializedEstateIsRefusedAsMigrationRequired() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = try await Self.makeEstate(in: directory, stamp: nil)
        let before = try Self.snapshot(in: directory)

        await #expect(throws: EstateFormatError.migrationRequired(current: .current, cause: .unstamped)) {
            try await Self.composeAndClose(databaseURL: url)
        }
        let after = try Self.snapshot(in: directory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }

    private static func openComposition(
        databaseURL: URL
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let storage = try await AriaMCPMain.checkedSQLiteStorage(
            databaseURL: databaseURL, encryption: .plaintext, frozen: false).storage
        let kit = GeniusLocusKit()
        do {
            let handle = try await AriaMCPMain.openEstate(
                kit: kit, storage: storage, owner: checkedStorageOwner,
                identityKeyStore: InMemoryEstateIdentityKeyStore(),
                registered: false, frozen: false, now: checkedStorageStampTime)
            return (kit, handle)
        } catch {
            await storage.close()
            throw error
        }
    }

    private static func composeAndClose(databaseURL: URL) async throws {
        let (kit, handle) = try await openComposition(databaseURL: databaseURL)
        try await kit.close(handle)
    }
}
