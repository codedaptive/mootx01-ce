// DrawerStore+FactClaimComparison.swift
//
// Comparing a stored fact row with a fact: claim, text and value.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// The stored state of a machine fact a refresh may write: an extracted
    /// fact (non-empty extraction schema) in the active cluster (a declared
    /// cluster-A raw, 0-3). A withdrawn row (raw 18, a user decline or an
    /// earlier machine replacement) and every other retired state, an
    /// undeclared raw included, are left as they are.
    static func isRefreshableFactRow(_ row: StorageRow) -> Bool {
        !string(row["extractionSchemaVersion"]).isEmpty
            && DeclaredStateRaws.isCurrentlyBelieved(int64(row["adjectiveBitmap"]) & 63)
    }

    /// True when the stored row and `fact` name the same grounded claim: the
    /// same source identity (`LocusID.key` as UTF-8 bytes), source digest,
    /// subject, predicate, object and evidence quote (`sameText`). This is the identity a refresh
    /// preserves and the guard a publication applies to an id that is already
    /// stored.
    static func sameStoredClaim(_ row: StorageRow, _ fact: KGFact) -> Bool {
        sameText(LocusID.key(string(row["sourceDrawerID"])), LocusID.key(fact.sourceDrawerID))
            && sameText(string(row["subject"]), fact.subject)
            && sameText(string(row["predicate"]), fact.predicate)
            && sameText(string(row["object"]), fact.object)
            && sameText(string(row["evidenceQuote"]), fact.evidenceQuote)
            && sameText(string(row["sourceDigest"]), fact.sourceDigest)
    }

    /// Whether `fact` positively replaces the stored `row` in a publication's
    /// retirement pass: the same subject, predicate, object and evidence
    /// quote, as UTF-8 bytes (`sameText`).
    static func replacesClaim(_ fact: KGFact, _ row: StorageRow) -> Bool {
        sameText(fact.subject, string(row["subject"])) && sameText(fact.predicate, string(row["predicate"]))
            && sameText(fact.object, string(row["object"])) && sameText(fact.evidenceQuote, string(row["evidenceQuote"]))
    }

    /// The text columns a refresh writes from `fact`: each extractor, schema
    /// and projection column whose stored value differs from the fact's as
    /// UTF-8 bytes (`sameText`).
    static func refreshedTextColumns(_ row: StorageRow, with fact: KGFact) -> [String: TypedValue] {
        var values: [String: TypedValue] = [:]
        for (column, value) in [("extractorProviderID", fact.extractorProviderID),
                                ("extractorModelID", fact.extractorModelID),
                                ("extractorModelVersion", fact.extractorModelVersion),
                                ("extractionSchemaVersion", fact.extractionSchemaVersion),
                                ("searchProjection", fact.searchProjection),
                                ("searchProjectionVersion", fact.searchProjectionVersion)]
            where !sameText(string(row[column]), value) { values[column] = .text(value) }
        return values
    }

    /// Whether two strings hold the same UTF-8 bytes. A fact being published
    /// may come from another device, and Swift's `String ==` treats
    /// canonically equivalent spellings (a precomposed and a decomposed `é`)
    /// as equal where the Rust port compares bytes, so every claim and column
    /// comparison in the refresh and retirement paths uses this. GeniusLocusKit's
    /// receiver uses its twin, `ReceivedText`.
    static func sameText(_ a: String, _ b: String) -> Bool {
        a.utf8.elementsEqual(b.utf8)
    }

    /// Whether two values are equal with every string compared as UTF-8
    /// bytes: `==`, then the bytes of every string they hold in the same
    /// order (dictionary entries ordered by key bytes). Twin of
    /// GeniusLocusKit's `ReceivedText.equal(value:_:)`. Limit: the walk
    /// knows `String` leaves, dictionaries, arrays, optionals, structs and
    /// enums; a `Set` (unstable order) or a `Character` field would need a
    /// case of its own. `KGFactCanonicalValue` holds neither.
    static func sameValue<T: Equatable>(_ a: T, _ b: T) -> Bool {
        a == b && utf8Strings(a) == utf8Strings(b)
    }

    /// Every string `value` holds, as UTF-8, depth first in declaration order;
    /// a dictionary's entries sorted by key bytes, each key before its value.
    private static func utf8Strings(_ value: Any) -> [[UInt8]] {
        if let string = value as? String { return [Array(string.utf8)] }
        let mirror = Mirror(reflecting: value)
        if mirror.displayStyle == .dictionary {
            let entries = mirror.children.map { entry -> (key: [[UInt8]], value: [[UInt8]]) in
                let pair = Array(Mirror(reflecting: entry.value).children)
                return (pair.count == 2 ? utf8Strings(pair[0].value) : [], pair.count == 2 ? utf8Strings(pair[1].value) : [])
            }
            return entries.sorted { $0.key.lexicographicallyPrecedes($1.key) { $0.lexicographicallyPrecedes($1) } }
                .flatMap { $0.key + $0.value }
        }
        return mirror.children.flatMap { utf8Strings($0.value) }
    }
}
