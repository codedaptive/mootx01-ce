import Foundation
import Testing
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite("Replaced-file close with pending restore", .serialized, .persistenceScratchDirectory)
struct ReplacedFileBulkRestoreCloseTests {
    struct Case: Sendable, CustomStringConvertible {
        let replacement: Replacement
        let bState: BState
        var description: String { "\(replacement.rawValue)/\(bState.rawValue)" }
        static let all = Replacement.allCases.flatMap { replacement in
            BState.allCases.map { Case(replacement: replacement, bState: $0) }
        }
    }

    @Test(arguments: Case.all)
    func closeAfterFailedRestore(testCase: Case) async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-replaced-bulk-close")
        let fixture = try ReplacementFixture(dir)
        var storage: SQLiteStorage? = try await admitEmpty(fixture.p)
        try await writeA(try #require(storage))
        await storage?.failNextSynchronousRestores(2)
        do {
            try await storage?.withBulkWrites(options: .relaxedDurability) {}
            Issue.record("Expected a synchronous restore error")
        } catch StorageError.backendError(let underlying) {
            #expect(underlying.contains("synchronous restore"))
        }
        #expect(try await storage?.synchronousLevel() == 0)
        let outcome = try fixture.replace(testCase.replacement)
        switch outcome {
        case .green: break
        case .refused, .partial:
            if case .refused = outcome { #expect(try await storage?.rowStore.count(table: "a_items", where: nil) == 2) }
            await storage?.close()
            storage = nil
            print("outcome \(testCase): \(outcome)")
            try fixture.verifyPartial(outcome)
            return
        }
        let held = try fixture.held(testCase.bState)
        let walSize = try fixture.beforeClose()
        await storage?.close()
        storage = nil
        try fixture.verifyAfterClose(walSize, held: held)
        print("outcome \(testCase): \(outcome)")
    }
}
