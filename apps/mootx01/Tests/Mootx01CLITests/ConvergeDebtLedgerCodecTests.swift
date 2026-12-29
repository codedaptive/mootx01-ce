import Foundation
import Testing
@testable import mootx01

@Suite("Convergence debt codec")
struct ConvergeDebtLedgerCodecTests {
    @Test func canonicalEncodingAndDecoding() throws {
        let vector = Data(#"{"owed":{"ssc-facts-backfill":["facts-pass","keyword-reindex"]},"version":1}"#.utf8)
        let owed: [String: Set<String>] = ["ssc-facts-backfill": ["keyword-reindex", "facts-pass"]]
        #expect(ConvergeDebtLedger.encode(owed) == vector)
        #expect(ConvergeDebtLedger.encode([:]) == Data(#"{"owed":{},"version":1}"#.utf8))
        #expect(try ConvergeDebtLedger.decode(nil) == [:])
        #expect(try ConvergeDebtLedger.decode(vector) == owed)
    }

    @Test(arguments: [
        #"{"owed":{"a":["x"]},"version":2}"#, "not json", "", #"{"version":1}"#,
        #"{"owed":{"a":"x"},"version":1}"#, #"{"owed":{"a":[1]},"version":1}"#,
    ])
    func malformedRecordsAreUnreadable(_ text: String) {
        #expect(throws: ConvergeDebtLedger.Unreadable.self) {
            try ConvergeDebtLedger.decode(Data(text.utf8))
        }
    }
}
