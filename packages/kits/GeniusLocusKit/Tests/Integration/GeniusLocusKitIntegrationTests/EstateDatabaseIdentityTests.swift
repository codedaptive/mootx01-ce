// EstateDatabaseIdentityTests.swift
//
// Which database a `NewEstateDatabase` token names: SQLite paths resolved
// through real directories and symbolic links, and in-memory storages by
// estate id. Integration (rule 11): the SQLite cases create real directories
// and links in the test's scratch directory.
//
// The Rust twin is rust/tests/integration/estate_database_identity_tests.rs.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("Estate database identity", .scratchDirectory)
struct EstateDatabaseIdentityTests {
    @Test func anAbsentPathWhoseParentDoesNotExistIsRefusedWithNoToken() throws {
        let url = TestScratch.directory.appendingPathComponent("missing/estate.sqlite")
        do {
            let token = try EstateDatabaseClassifier.sqliteFile(at: url)
            Issue.record("expected a storage refusal, got \(String(describing: token))")
        } catch let EstateFormatError.storage(reason) {
            #expect(reason.contains("cannot resolve the parent directory"))
        } catch {
            Issue.record("expected EstateFormatError.storage, got \(error)")
        }
    }

    @Test func twoFileNamesInOneDirectoryAreTwoDatabases() throws {
        let a = TestScratch.directory.appendingPathComponent("a.sqlite")
        let b = TestScratch.directory.appendingPathComponent("b.sqlite")
        let tokenA = try #require(try EstateDatabaseClassifier.sqliteFile(at: a))
        let tokenB = try #require(try EstateDatabaseClassifier.sqliteFile(at: b))
        let anotherTokenA = try #require(try EstateDatabaseClassifier.sqliteFile(at: a))
        #expect(tokenA != tokenB)
        #expect(tokenA == anotherTokenA)
    }

    @Test func aDotSegmentInTheParentNamesTheSameDatabase() throws {
        let dir = TestScratch.directory
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("sub"), withIntermediateDirectories: false)
        let plain = try #require(try EstateDatabaseClassifier.sqliteFile(at: dir.appendingPathComponent("a.sqlite")))
        let dot = try #require(try EstateDatabaseClassifier.sqliteFile(at: dir.appendingPathComponent("./a.sqlite")))
        let dotDot = try #require(try EstateDatabaseClassifier.sqliteFile(at: dir.appendingPathComponent("sub/../a.sqlite")))
        #expect(dot == plain)
        #expect(dotDot == plain)
    }

    @Test func aLinkedParentDirectoryNamesTheSameDatabase() throws {
        let real = TestScratch.directory.appendingPathComponent("real")
        let link = TestScratch.directory.appendingPathComponent("link")
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: false)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
        let realToken = try #require(try EstateDatabaseClassifier.sqliteFile(at: real.appendingPathComponent("a.sqlite")))
        let linkedToken = try #require(try EstateDatabaseClassifier.sqliteFile(at: link.appendingPathComponent("a.sqlite")))
        #expect(linkedToken == realToken)
    }

    @Test func inMemoryStoragesAreOneDatabaseExactlyWhenTheirEstateIDsAreEqual() async throws {
        let id = UUID()
        let first = InMemoryStorage(configuration: EstateConfiguration(estateID: id, backend: .inMemory))
        let same = InMemoryStorage(configuration: EstateConfiguration(estateID: id, backend: .inMemory))
        let different = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        guard case let .new(firstToken) = try await EstateDatabaseClassifier.classify(storage: first),
              case let .new(sameToken) = try await EstateDatabaseClassifier.classify(storage: same),
              case let .new(differentToken) = try await EstateDatabaseClassifier.classify(storage: different) else {
            Issue.record("never-opened in-memory storages must be new")
            return
        }
        #expect(firstToken == sameToken)
        #expect(firstToken != differentToken)
        #expect(try firstToken.isFor(same))
        #expect(try !firstToken.isFor(different))
    }
}
