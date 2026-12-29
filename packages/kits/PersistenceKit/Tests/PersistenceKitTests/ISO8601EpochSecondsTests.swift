// Swift half of the shared epoch-seconds fixture; twin of the Rust test in
// rust/src/timestamp/format_iso8601_epoch_seconds_tests.rs.

import Foundation
import PersistenceKit
import Testing

@Suite("ISO8601 epoch-seconds shared fixture")
struct ISO8601EpochSecondsTests {
    @Test func formatIso8601EpochSecondsMatchesTheSwiftFixture() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/timestamp_epoch_seconds.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        let rows = text.split(whereSeparator: \.isNewline).filter {
            !$0.hasPrefix("#") && !$0.allSatisfy(\.isWhitespace)
        }
        #expect(rows.count == 33, "the fixture has 33 data rows, found \(rows.count)")
        for row in rows {
            let columns = row.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            try #require(columns.count == 3, "expected 3 columns: \(row)")
            let seconds = try #require(Double(columns[0]), "\(columns[2]): invalid seconds \(columns[0])")
            #expect(
                ISO8601.string(from: Date(timeIntervalSince1970: seconds)) == columns[1],
                "\(columns[2]): \(columns[0]) seconds should print as \(columns[1])"
            )
        }
    }
}
