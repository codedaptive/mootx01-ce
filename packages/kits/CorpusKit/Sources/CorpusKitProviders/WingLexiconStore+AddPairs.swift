import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

extension WingLexiconStore {
    static func addPairs(from documents: [WingLexiconDocument],
                         into pairs: inout [String: [String: UInt64]]) throws {
        var events = 0
        for document in documents {
            let terms = defaultKeywordTokens(document.text)
            let n = terms.count
            let (product, overflow) = n.multipliedReportingOverflow(by: n < 5 ? max(0, n - 1) : 8)
            guard !overflow else { throw WingLexiconError.workLimit }
            let cost = n < 5 ? product : product - 20
            guard cost <= 1_000_000 - events else { throw WingLexiconError.workLimit }
            events += cost
            for center in terms.indices {
                let lower = max(0, center - 4)
                let upper = min(terms.count, center + 5)
                for context in lower..<upper where context != center {
                    let old = pairs[terms[center]]?[terms[context]] ?? 0
                    let (next, overflow) = old.addingReportingOverflow(1)
                    guard !overflow else { throw WingLexiconError.workLimit }
                    pairs[terms[center], default: [:]][terms[context]] = next
                }
            }
        }
    }
}
