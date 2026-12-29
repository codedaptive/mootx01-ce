import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func forEachMatchingRow(
        in t: InMemoryTable,
        where predicate: StoragePredicate?,
        _ body: (InMemoryRowIdentity, [String: TypedValue]) -> Void
    ) {
        guard let predicate else {
            for (k, row) in t.rows { body(k, row) }
            return
        }
        func visit(_ k: InMemoryRowIdentity, _ row: [String: TypedValue]) {
            rowsEvaluated += 1
            if PredicateEvaluator.evaluate(predicate, against: row) { body(k, row) }
        }
        guard let candidates = t.keyIndex.candidates(predicate: predicate) else {
            for (k, row) in t.rows { visit(k, row) }
            return
        }
        for k in candidates {
            if let row = t.rows[k] { visit(k, row) }
        }
    }
}
