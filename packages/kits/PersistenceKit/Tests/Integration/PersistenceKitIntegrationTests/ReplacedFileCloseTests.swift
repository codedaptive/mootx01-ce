import Foundation
import Testing
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite("Replaced-file close", .serialized, .persistenceScratchDirectory)
struct ReplacedFileCloseTests {
    enum AState: String, CaseIterable { case aWithData, aMinimal }
    enum Release: String, CaseIterable { case closeThenRelease, releaseOnly }
    struct Case: Sendable, CustomStringConvertible {
        let replacement: Replacement
        let bState: BState
        let aState: AState
        let release: Release
        var description: String { "\(replacement.rawValue)/\(bState.rawValue)/\(aState.rawValue)/\(release.rawValue)" }
        static let all = Replacement.allCases.flatMap { replacement in
            BState.allCases.flatMap { b in
                AState.allCases.flatMap { a in
                    Release.allCases.map { Case(replacement: replacement, bState: b, aState: a, release: $0) }
                }
            }
        }
    }

    struct AfterCloseCase: Sendable, CustomStringConvertible {
        let replacement: Replacement
        let placement: BPlacement
        var description: String { "afterClose/\(replacement.rawValue)/\(placement.rawValue)" }
        static let all = Replacement.allCases.flatMap { method in
            BPlacement.allCases.map { AfterCloseCase(replacement: method, placement: $0) }
        }
    }

    @Test(arguments: AfterCloseCase.all)
    func replacedAfterClose(testCase: AfterCloseCase) async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-replaced-after-close")
        let fixture = try ReplacementFixture(dir, buildRaw: false)
        var storage: SQLiteStorage? = try await admitEmpty(fixture.p)
        try await writeA(try #require(storage))
        await storage?.close()
        storage = nil
        try await buildReplacementB(fixture.q, placement: testCase.placement)
        let outcome = try fixture.replace(testCase.replacement)
        guard case .green = outcome else {
            Issue.record("Expected replacement after close, got \(outcome) for \(testCase)")
            return
        }
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(
            url: URL(fileURLWithPath: fixture.p), busyTimeout: 5))
        var reopened = try SQLiteStorage.admit(configuration: config)
        try #require(reopened != nil)
        try await reopened?.activate()
        try await reopened?.openExisting(schema: replacementBSchema)
        #expect(try await reopened?.rowStore.count(table: "b_rows", where: nil) == 3)
        for id in ["b-one", "b-two", "b-three"] {
            #expect(try await reopened?.rowStore.count(table: "b_rows", where:
                .eq(Column(table: "b_rows", name: "id"), .text(id))) == 1)
        }
        #expect(try await reopened?.tableExists("a_items") == false)
        let reader = try RawDatabase(fixture.p)
        #expect(try reader.scalar("PRAGMA integrity_check") == "ok")
        try reader.close()
        await reopened?.close()
        reopened = nil
        print("outcome \(testCase): green")
    }

    @Test(arguments: Case.all)
    func closeAfterReplacement(testCase: Case) async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-replaced-close")
        let fixture = try ReplacementFixture(dir)
        var storage: SQLiteStorage? = try await admitEmpty(fixture.p)
        if testCase.aState == .aWithData { try await writeA(try #require(storage)) }
        let reader = try RawDatabase(fixture.p)
        let pages = try #require(Int(try reader.scalar("PRAGMA page_count")))
        #expect(pages > 0)
        if testCase.aState == .aWithData {
            #expect(try reader.scalar("SELECT group_concat(id, ',') FROM (SELECT id FROM a_items ORDER BY id)") == "a-one,a-two")
        }
        try reader.close()
        let outcome = try fixture.replace(testCase.replacement)
        switch outcome {
        case .green: break
        case .refused, .partial:
            if case .refused = outcome, testCase.aState == .aWithData {
                #expect(try await storage?.rowStore.count(table: "a_items", where: nil) == 2)
            }
            if testCase.release == .closeThenRelease { await storage?.close() }
            storage = nil
            print("outcome \(testCase): \(outcome)")
            try fixture.verifyPartial(outcome)
            return
        }
        let held = try fixture.held(testCase.bState)
        let walSize = try fixture.beforeClose()
        if testCase.release == .closeThenRelease { await storage?.close() }
        storage = nil
        try fixture.verifyAfterClose(walSize, held: held)
        print("outcome \(testCase): \(outcome)")
    }
}

extension ReplacementFixture {
    func snapshot(_ selection: [Int]? = nil) throws -> [FileState?] {
        try (selection ?? Array(paths.indices)).map { index in
            let path = paths[index]
            do {
                let attrs = try FileManager.default.attributesOfItem(atPath: path)
                guard let size = (attrs[.size] as? NSNumber)?.int64Value else {
                    throw StorageError.backendError(underlying: "stat \(path): missing size")
                }
                return FileState(size: size, device: (attrs[.systemNumber] as? NSNumber)?.int64Value,
                                 inode: (attrs[.systemFileNumber] as? NSNumber)?.int64Value)
            } catch {
                let ns = error as NSError
                let underlying = (ns.userInfo[NSUnderlyingErrorKey] as? NSError) ?? ns
                if (ns.domain == NSCocoaErrorDomain && [NSFileNoSuchFileError, NSFileReadNoSuchFileError].contains(ns.code))
                    || (underlying.domain == NSPOSIXErrorDomain && underlying.code == Int(POSIXErrorCode.ENOENT.rawValue)) {
                    return nil
                }
                throw StorageError.backendError(underlying: "stat \(path): \(error)")
            }
        }
    }
    func verifyPartial(_ outcome: Outcome) throws {
        guard case .partial(let moved, let before) = outcome else { return }
        let after = try snapshot(moved)
        for index in moved.indices { #expect(after[index] == before[index], "path \(paths[moved[index]])") }
    }
}
