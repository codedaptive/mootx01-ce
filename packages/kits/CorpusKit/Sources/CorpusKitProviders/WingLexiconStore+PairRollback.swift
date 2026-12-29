import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

extension WingLexiconStore {
    /// One change's rollback record in `foldMutations`. Every write the change
    /// makes to the stored pairs goes through it, and it saves what it
    /// overwrites the first time: the pair's old value (nil if absent) and
    /// whether the term's map existed. Its size follows the change, not the
    /// stored state, and `restore` puts back exactly the change's start.
    struct PairRollback {
        private struct Key: Hashable { let term: String; let context: String }
        private var termExisted: [String: Bool] = [:]
        private var oldValues: [Key: UInt64?] = [:]
        var entries: Int { termExisted.count + oldValues.count }

        private mutating func saveTerm(_ term: String, of pairs: [String: [String: UInt64]]) {
            if termExisted[term] == nil { termExisted[term] = pairs[term] != nil }
        }

        private mutating func write(_ value: UInt64?, term: String, context: String,
                                    into pairs: inout [String: [String: UInt64]]) {
            saveTerm(term, of: pairs)
            let key = Key(term: term, context: context)
            if oldValues.index(forKey: key) == nil { oldValues[key] = .some(pairs[term]?[context]) }
            if let value { pairs[term, default: [:]][context] = value } else { pairs[term]?[context] = nil }
        }

        /// Subtracts `old` from `pairs`; false when a pair is absent or smaller.
        /// The pairs it can subtract are still written, as the caller restores.
        mutating func subtract(_ old: [String: [String: UInt64]],
                               from pairs: inout [String: [String: UInt64]]) -> Bool {
            var complete = true
            for (term, contexts) in old {
                for (context, value) in contexts {
                    guard let existing = pairs[term]?[context], existing >= value else { complete = false; continue }
                    write(existing == value ? nil : existing - value, term: term, context: context, into: &pairs)
                }
                if pairs[term]?.isEmpty == true { saveTerm(term, of: pairs); pairs[term] = nil }
            }
            return complete
        }

        /// Adds `delta` to `pairs`; a sum past `UInt64.max` throws `workLimit`.
        mutating func merge(_ delta: [String: [String: UInt64]],
                            into pairs: inout [String: [String: UInt64]]) throws {
            for (term, contexts) in delta {
                for (context, value) in contexts {
                    let (sum, overflow) = (pairs[term]?[context] ?? 0).addingReportingOverflow(value)
                    guard !overflow else { throw WingLexiconError.workLimit }
                    write(sum, term: term, context: context, into: &pairs)
                }
            }
        }

        func restore(_ pairs: inout [String: [String: UInt64]]) {
            for (key, old) in oldValues {
                if let old { pairs[key.term, default: [:]][key.context] = old } else { pairs[key.term]?[key.context] = nil }
            }
            for (term, existed) in termExisted {
                if !existed { pairs[term] = nil } else if pairs[term] == nil { pairs[term] = [:] }
            }
        }
    }
}
