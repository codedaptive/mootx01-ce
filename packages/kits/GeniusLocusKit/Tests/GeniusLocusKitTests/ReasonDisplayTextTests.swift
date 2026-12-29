import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

@Suite("ReasonDisplayTextTests")
struct ReasonDisplayTextTests {
    @Test(arguments: [
        (SignalReadError.invalidMode("x"), "invalid signal mode: x"),
        (.invalidLimit(0), "invalid signal limit: 0"),
        (.invalidBudget(0), "invalid signal budget: 0"),
        (.emptyQuery, "empty signal query"),
        (.unsupportedFilter, "unsupported signal filter"),
    ])
    func signalReadDescription(_ row: (SignalReadError, String)) {
        #expect(row.0.description == row.1)
    }

    @Test(arguments: [
        (EstateFormatError.unsupported(
            found: EstateFormatVersion(major: 1, minor: 18),
            current: EstateFormatVersion(major: 1, minor: 19)
        ), "estate format 1.18 is not directly supported by GLK 1.19"),
        (.storage(reason: "disk gone"), "estate format storage failure: disk gone"),
    ])
    func estateFormatDescription(_ row: (EstateFormatError, String)) {
        #expect(row.0.description == row.1)
    }

    @Test(arguments: databaseStateRows)
    func estateDatabaseStateDescription(_ row: DatabaseStateRow) async throws {
        let state: EstateDatabaseState
        switch row.state {
        case "new":
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            guard case .new(let token) = try await EstateDatabaseClassifier.classify(storage: storage) else {
                Issue.record("Expected a new database token")
                return
            }
            state = .new(token)
        case "notAnEstate": state = .notAnEstate
        case "migrationRequired": state = .migrationRequired
        case "stamped":
            state = .stamped(EstateFormatVersion(major: try #require(row.major), minor: try #require(row.minor)))
        default:
            Issue.record("Unexpected database state vector: \(row.state)")
            return
        }
        #expect(String(describing: state) == row.expected)
    }

    @Test(arguments: [
        (GrantStore.GrantStoreError.corruptRow("missing id"), "corrupt grant row: missing id"),
        (.corruptIssuedAt(storedText: "yesterday"), "grants.issued_at is not an ISO-8601 date: yesterday"),
    ])
    func grantStoreErrorDescription(_ row: (GrantStore.GrantStoreError, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test(arguments: [
        (DerivationStoreError.invalid("bad source"), "invalid derivation: bad source"),
        (.collision("duplicate"), "derivation collision: duplicate"),
        (.sourceChanged, "derivation source changed"),
    ])
    func derivationStoreErrorDescription(_ row: (DerivationStoreError, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test(arguments: [
        (SubjectProducerError.refused(reason: "guardrail"), "refused: guardrail"),
        (.unavailable(reason: "busy"), "unavailable: busy"),
    ])
    func subjectProducerErrorDescription(_ row: (SubjectProducerError, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test(arguments: [
        (ComposedRecallError.absentColumn(signal: .bm25), "threshold names the score column `bm25`, which a unit does not carry"),
        (.absentColumn(signal: .span), "threshold names the score column `span`, which a unit does not carry"),
        (.absentColumn(signal: .fact), "threshold names the score column `fact`, which a unit does not carry"),
        (.timeWindowWithoutAsOf, "a time-window threshold needs an as_of"),
    ])
    func composedRecallErrorDescription(_ row: (ComposedRecallError, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test(arguments: [
        (DatasetFilingError.storageUnavailable("storage offline"), "storage offline"),
        (.createFailed("create failed"), "create failed"),
        (.appendFailed("append failed"), "append failed"),
        (.handleFailed("capture failed"), "capture failed"),
    ])
    func datasetFilingErrorDescription(_ row: (DatasetFilingError, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test(arguments: [
        (LatticeScoreError.invalidPolicy, "invalid lattice policy"),
        (.invalidResult, "invalid lattice result"),
        (.unavailable, "lattice scoring unavailable"),
    ])
    func latticeScoreErrorDescription(_ row: (LatticeScoreError, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test(arguments: [
        (MatrixRecordError.corrupt("bad row"), "corrupt matrix record: bad row"),
        (.workingSetLimit("too large"), "matrix working set limit: too large"),
        (.publicationConflict, "matrix publication conflict"),
        (.sourceChanged, "matrix source changed"),
        (.maintenanceUnavailable, "matrix maintenance unavailable"),
    ])
    func matrixRecordErrorDescription(_ row: (MatrixRecordError, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test(arguments: [
        (FactPublicationRefusal.sourceChangedDuringExtraction, "source_changed_during_extraction"),
    ])
    func factPublicationRefusalDescription(_ row: (FactPublicationRefusal, String)) {
        #expect(String(describing: row.0) == row.1)
    }

    @Test
    func failingFormatReadIsStorageError() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await EstateFormatStore(storage: storage).stamp(.current, now: Date(timeIntervalSince1970: 0))
        let counter = NthQueryCounter(
            table: "glk_estate_format", passCount: 0,
            error: .backendUnavailable(reason: "unreadable")
        )
        let store = EstateFormatStore(storage: NthQueryFaultingStorage(wrapping: storage, counter: counter))
        do {
            _ = try await store.readIfPresent()
            Issue.record("Expected a storage error from the failing format read")
        } catch let error as EstateFormatError {
            guard case .storage = error else {
                Issue.record("Expected EstateFormatError.storage")
                return
            }
            #expect(error.description.hasPrefix("estate format storage failure: "))
        }
    }
}
