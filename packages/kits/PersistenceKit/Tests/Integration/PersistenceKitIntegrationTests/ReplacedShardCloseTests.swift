import Foundation
import Testing
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite("Replaced shard close", .serialized, .persistenceScratchDirectory)
struct ReplacedShardCloseTests {
    enum AState: String, CaseIterable { case written, neverWritten }
    struct Case: Sendable, CustomStringConvertible {
        let replacement: Replacement
        let bState: BState
        let aState: AState
        var description: String { "\(replacement.rawValue)/\(bState.rawValue)/\(aState.rawValue)" }
        static let all = Replacement.allCases.flatMap { replacement in
            BState.allCases.flatMap { b in
                AState.allCases.map { Case(replacement: replacement, bState: b, aState: $0) }
            }
        }
    }

    @Test(arguments: Case.all)
    func closeAfterReplacement(testCase: Case) throws {
        let dir = try PersistenceScratchDirectory.directory("pk-replaced-shard")
        let fixture = try ReplacementFixture(dir)
        let url = URL(fileURLWithPath: fixture.p)
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
        let shard = try SQLiteShard(url: url, configuration: config)
        if testCase.aState == .written {
            try shard.exec("CREATE TABLE a_rows(id TEXT PRIMARY KEY); INSERT INTO a_rows VALUES ('a-one'),('a-two');")
            #expect(try rawScalar(shard.connection.handle, "SELECT count(*) FROM a_rows") == "2")
        }
        let pages = try #require(Int(try rawScalar(shard.connection.handle, "PRAGMA page_count")))
        print("shard page_count \(testCase): \(pages)")
        #expect(pages > 0)
        let outcome = try fixture.replace(testCase.replacement)
        switch outcome {
        case .green: break
        case .refused, .partial:
            if case .refused = outcome, testCase.aState == .written {
                #expect(try rawScalar(shard.connection.handle, "SELECT count(*) FROM a_rows") == "2")
            }
            shard.close()
            print("outcome \(testCase): \(outcome)")
            try fixture.verifyPartial(outcome)
            return
        }
        let held = try fixture.held(testCase.bState)
        let walSize = try fixture.beforeClose()
        shard.close()
        try fixture.verifyAfterClose(walSize, held: held)
        print("outcome \(testCase): \(outcome)")
    }
}
