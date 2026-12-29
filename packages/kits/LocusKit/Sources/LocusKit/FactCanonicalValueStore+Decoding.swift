import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

extension FactCanonicalValueStore {
    /// Decodes stored `canonical_payload` bytes in the shared format, or nil
    /// when they are not a canonical value: undecodable, nested deeper than
    /// `maximumPayloadNesting` or otherwise outside the shape both ports decode
    /// identically (`hasSharedShape`), carrying U+0000 in an identity field (the
    /// fields `values` cross-checks against the row's columns), or carrying a
    /// template payload confidence or finder confidence outside [0, 1]
    /// (`confidencesInRange`). The shared vector's `rejected` and `accepted`
    /// tables pin which payloads decode and which are refused.
    public static func decodePayload(_ bytes: Data) -> KGFactCanonicalValue? {
        guard hasSharedShape(bytes),
              let value = try? JSONDecoder().decode(KGFactCanonicalValue.self, from: bytes),
              [value.catalogID, value.catalogDigest, value.shapeID, value.predicateID, value.normalizedValue]
                .allSatisfy({ !$0.unicodeScalars.contains("\u{0}") }),
              confidencesInRange(value) else { return nil }
        return value
    }

    /// Whether the template payload's confidences, where present, lie in
    /// [0, 1]. Writers produce only such values (contract 2.0.0 C16 and C17);
    /// a stored row outside the range, which a tampered or synced row could
    /// carry into the quality rank, is not a canonical value.
    static func confidencesInRange(_ value: KGFactCanonicalValue) -> Bool {
        guard let payload = value.templatePayload else { return true }
        return [payload.confidence, payload.finderConfidence].compactMap { $0 }.allSatisfy { (0...1).contains($0) }
    }

    /// The shared-format value of bytes in the snake_case encoding that stored
    /// rows may still hold (snake_case keys, the assertion kind as a name,
    /// absent optionals as `null`), or nil when the bytes are not in that
    /// encoding or `mootx01 upgrade` cannot convert them (an unknown assertion
    /// name or vocabulary value, or an identity `insert` refuses). Readers use
    /// it only to decide that a row needs the upgrade; the upgrade's
    /// convergence uses it to rewrite the row. The two therefore agree on every
    /// row.
    public static func earlierRustPayloadValue(_ bytes: Data) -> KGFactCanonicalValue? {
        guard hasSharedShape(bytes),
              let old = try? JSONDecoder().decode(EarlierRustCanonicalValue.self, from: bytes),
              let value = old.sharedValue,
              let encoded = try? encodedPayload(value) else { return nil }
        // The converted value must be one the shared decoder accepts.
        return decodePayload(encoded)
    }
}
