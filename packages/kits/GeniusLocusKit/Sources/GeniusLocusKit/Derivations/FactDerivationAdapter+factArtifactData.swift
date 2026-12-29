import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// The bytes of a fact result's artifact (`facts-v1`, `canonical-facts-v1`):
    /// `DerivationIdentity.canonicalData`'s key order and escaping, with each
    /// fact's `filedAt` in reference-date seconds, the fact-result wire form
    /// (GENIUSLOCUSKIT_INTERFACE, Fact-result
    /// artifacts). `KGFact.filedAt` is the only
    /// date either artifact carries. Every other derivation kind keeps
    /// `canonicalData`'s milliseconds, which none of them reaches with a date.
    static func factArtifactData<T: Encodable>(_ value: T) throws -> Data {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        encoder.dateEncodingStrategy = .custom { date, encoder in
            var container = encoder.singleValueContainer()
            try container.encode(try wireFiledAt(date))
        }
        return try encoder.encode(value)
    }

    /// The wire value of a fact's `filedAt`: the date at whole milliseconds
    /// (storage keeps milliseconds), as reference-date seconds, computed as
    /// `filed_at as f64 / 1000.0 - 978_307_200.0`, so a receiver compares the
    /// same double. 978_307_200 is the
    /// seconds from 1970-01-01 to 2001-01-01, Foundation's reference date.
    static func wireFiledAt(_ date: Date) throws -> Double {
        // A stored date is far inside 9e15 ms (PersistenceKit clamps to years
        // 0001-9999), so this guard only refuses a corrupt value; it is kept
        // so a non-finite or clamped date is refused rather than sent.
        let millis = EpochMillis.from(date)
        guard date.timeIntervalSince1970.isFinite,
              millis > -9_000_000_000_000_000, millis < 9_000_000_000_000_000 else {
            throw DerivationStoreError.invalid("fact filedAt out of range")
        }
        return Double(millis) / 1000 - 978_307_200
    }
}
