// StorageWrapperForwardingTests+HasNoTables.swift: the hasNoTables() pass-through tests of StorageWrapperForwardingTests.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

extension StorageWrapperForwardingTests {

    private func hasNoTablesBase(_ outcome: Result<Bool, StorageError>) -> RecordingStorage {
        RecordingStorage(
            base: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            hasNoTablesOutcome: outcome)
    }

    /// Asks `storage` for the database fact and returns the answer as a value, or
    /// the StorageError it threw. A thrown `featureGated` default is caught here,
    /// so it fails the assertion that compares it, not the test as a throw.
    private func hasNoTablesAnswer(of storage: any Storage) async throws -> Result<Bool, StorageError> {
        do {
            return .success(try await storage.hasNoTables())
        } catch let error as StorageError {
            return .failure(error)
        }
    }

    @Test("InboundSyncStorage hands the base's hasNoTables true back unchanged")
    func inbound_has_no_tables_true() async throws {
        let base = hasNoTablesBase(.success(true))
        let answer = try await hasNoTablesAnswer(of: InboundSyncStorage(wrapping: base, now: TestInstant.clock))
        #expect(answer == .success(true), "the base answers true; the wrapper must too")
        #expect(base.calls == ["hasNoTables"], "the wrapper asks the base exactly once")
    }

    @Test("InboundSyncStorage hands the base's hasNoTables false back unchanged")
    func inbound_has_no_tables_false() async throws {
        let base = hasNoTablesBase(.success(false))
        let answer = try await hasNoTablesAnswer(of: InboundSyncStorage(wrapping: base, now: TestInstant.clock))
        #expect(answer == .success(false), "the base answers false; the wrapper must too")
        #expect(base.calls == ["hasNoTables"], "the wrapper asks the base exactly once")
    }

    @Test("InboundSyncStorage hands the base's hasNoTables StorageError back unchanged")
    func inbound_has_no_tables_error() async throws {
        let base = hasNoTablesBase(.failure(catalogError))
        let answer = try await hasNoTablesAnswer(of: InboundSyncStorage(wrapping: base, now: TestInstant.clock))
        #expect(answer == .failure(catalogError), "the base throws catalogError; the wrapper must throw the same error")
        #expect(base.calls == ["hasNoTables"], "the wrapper asks the base exactly once")
    }

    @Test("SensitivityFilteredStorage hands the base's hasNoTables true back unchanged")
    func sensitivity_has_no_tables_true() async throws {
        let base = hasNoTablesBase(.success(true))
        let answer = try await hasNoTablesAnswer(of: SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock))
        #expect(answer == .success(true), "the base answers true; the wrapper must too")
        #expect(base.calls == ["hasNoTables"], "the wrapper asks the base exactly once")
    }

    @Test("SensitivityFilteredStorage hands the base's hasNoTables false back unchanged")
    func sensitivity_has_no_tables_false() async throws {
        let base = hasNoTablesBase(.success(false))
        let answer = try await hasNoTablesAnswer(of: SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock))
        #expect(answer == .success(false), "the base answers false; the wrapper must too")
        #expect(base.calls == ["hasNoTables"], "the wrapper asks the base exactly once")
    }

    @Test("SensitivityFilteredStorage hands the base's hasNoTables StorageError back unchanged")
    func sensitivity_has_no_tables_error() async throws {
        let base = hasNoTablesBase(.failure(catalogError))
        let answer = try await hasNoTablesAnswer(of: SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock))
        #expect(answer == .failure(catalogError), "the base throws catalogError; the wrapper must throw the same error")
        #expect(base.calls == ["hasNoTables"], "the wrapper asks the base exactly once")
    }
}
