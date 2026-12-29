import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import LocusKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
@testable import aria_mcp

@Suite("aria-mcp estate format step")
struct EstateFormatStepTests {
    /// The instant `Estate.create` records. Fixed so the fixture is deterministic.
    private static let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test func newStateCreatesWithTheSameToken() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        guard case let .new(token) = try await EstateDatabaseClassifier.classify(storage: storage) else {
            Issue.record("a fresh in-memory database must classify as new")
            return
        }

        #expect(try AriaMCPMain.formatStep(for: .new(token)) == .create(token))
    }

    @Test func currentStampSelectsPrepare() throws {
        #expect(try AriaMCPMain.formatStep(for: .stamped(.current)) == .prepare)
    }

    struct NonCurrentStamp: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let found: EstateFormatVersion
        let error: EstateFormatError
        let description: String
    }

    static let nonCurrentStamps: [NonCurrentStamp] = [
        .init(testDescription: "0.9", found: .init(major: 0, minor: 9),
              error: .belowCompiledFloor(found: .init(major: 0, minor: 9), floor: .v1_0),
              description: "estate format 0.9 is below this build's compiled migration floor 1.0"),
        .init(testDescription: "1.0", found: .v1_0,
              error: .migrationRequired(current: .current, cause: .formatStamp(stored: .v1_0, required: .current)),
              description: "estate format 1.0 requires migration to 1.19; run mootx01 upgrade with the estate stopped"),
        .init(testDescription: "1.18", found: .v1_18,
              error: .migrationRequired(current: .current, cause: .formatStamp(stored: .v1_18, required: .current)),
              description: "estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped"),
        .init(testDescription: "1.20", found: .init(major: 1, minor: 20),
              error: .unsupported(found: .init(major: 1, minor: 20), current: .v1_19),
              description: "estate format 1.20 is not directly supported by GLK 1.19"),
    ]

    @Test(arguments: nonCurrentStamps)
    func nonCurrentStampIsRefused(row: NonCurrentStamp) {
        #expect(GLKMigrationCatalog.compiledFloor == .v1_0)
        do {
            _ = try AriaMCPMain.formatStep(for: .stamped(row.found))
            Issue.record("expected \(row.error), but no error was thrown")
        } catch let error as EstateFormatError {
            #expect(error == row.error)
            #expect(error.description == row.description)
        } catch {
            Issue.record("expected \(row.error), but caught \(error)")
        }
    }

    @Test func migrationRequiredStateThrowsTypedRefusal() {
        #expect(throws: EstateFormatError.migrationRequired(current: .current, cause: .unstamped)) {
            try AriaMCPMain.formatStep(for: .migrationRequired)
        }
    }

    @Test func notAnEstateStateThrowsCreationRefusal() {
        #expect(throws: AriaMCPMain.CreationRefusal.notAnEstate) {
            try AriaMCPMain.formatStep(for: .notAnEstate)
        }
        #expect(AriaMCPMain.CreationRefusal.notAnEstate.description ==
            "the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it")
    }

    @Test func freshInMemoryTokenIsBoundToItsStorage() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let other = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let step = try await AriaMCPMain.formatStep(classifying: storage)
        let sameState = try await EstateDatabaseClassifier.classify(storage: storage)
        let otherState = try await EstateDatabaseClassifier.classify(storage: other)
        guard case let .create(token) = step,
              case let .new(sameToken) = sameState,
              case let .new(otherToken) = otherState else {
            Issue.record("fresh in-memory databases must select creation and classify as new")
            return
        }
        #expect(token == sameToken)
        #expect(token != otherToken)
    }

    @Test func initializedUnstampedInMemoryRequiresMigration() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "format-step-tests"), now: Self.now)

        await #expect(throws: EstateFormatError.migrationRequired(current: .current, cause: .unstamped)) {
            try await AriaMCPMain.formatStep(classifying: storage)
        }
    }

    @Test func currentStampedInMemorySelectsPrepare() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "format-step-tests"), now: Self.now)
        try await EstateFormatStore(storage: storage).stamp(.current, now: Date(timeIntervalSince1970: 0))

        #expect(try await AriaMCPMain.formatStep(classifying: storage) == .prepare)
    }

    @Test func olderStampedInMemoryIsRefusedAndLeftUnchanged() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "format-step-tests"), now: Self.now)
        let older = EstateFormatVersion(major: EstateFormatVersion.current.major, minor: EstateFormatVersion.current.minor - 1)
        try await EstateFormatStore(storage: storage).stamp(older, now: Date(timeIntervalSince1970: 0))
        let before = try await Self.observedState(of: storage)

        await #expect(throws: EstateFormatError.migrationRequired(
            current: .current, cause: .formatStamp(stored: older, required: .current))) {
            try await AriaMCPMain.formatStep(classifying: storage)
        }

        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == older)
        #expect(try await Self.observedState(of: storage) == before)
    }
}
