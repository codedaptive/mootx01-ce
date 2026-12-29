#if GLK_MIGRATION_V1_16_TO_V1_17
import Foundation
import GeniusLocusKit
import PersistenceKit

extension GrantWireFormMigration {
    /// The new-form `lifetime_json` for `text`: `text` itself when it already
    /// is the new form, the conversion of a legacy Swift or Rust form, or `nil`.
    package static func convertedLifetime(_ text: String) -> String? {
        let data = Data(text.utf8)
        // The column reader, so a text the read path refuses is never kept as
        // the new form.
        if (try? GrantWireForm.lifetime(fromColumn: text)) != nil { return text }
        if let legacy = try? JSONDecoder().decode(LegacyRustUntil.self, from: data), legacy.type == "until" {
            // Rust's rule for Unix seconds (`Grant::stored_instant`): round
            // half away from zero to the millisecond (`epoch_millis_from_secs`),
            // then clamp to the codec's round-trip range, 0001-01-01T00:00:00.000Z
            // to 9999-12-31T23:59:59.999Z, so both ports convert every finite
            // deadline to the same text. A deadline whose milliseconds overflow
            // to ±infinity clamps to the range's end, as Rust saturates it; JSON
            // carries no NaN, and a finite deadline times 1000 is never NaN.
            let millis = (legacy.deadline * 1000).rounded(.toNearestOrAwayFromZero)
            let clamped = Int64(min(max(millis, -62_135_596_800_000), 253_402_300_799_999))
            return GrantWireForm.json(.until(codecInstant(epochMilliseconds: clamped)))
        }
        guard let legacy = try? JSONDecoder().decode(LegacySwiftLifetime.self, from: data) else { return nil }
        return GrantWireForm.json(legacy.lifetime)
    }

    /// The `Date` the PersistenceKit codec reads for `ms`: whole seconds on
    /// the reference-date scale plus `ms / 1000`, which the codec's writer
    /// prints back to the same millisecond.
    static func codecInstant(epochMilliseconds ms: Int64) -> Date {
        let seconds = ms >= 0 ? ms / 1000 : (ms - 999) / 1000
        let fraction = ms - seconds * 1000
        return Date(timeIntervalSinceReferenceDate: Double(seconds - 978_307_200) + Double(fraction) / 1000)
    }
}

/// The pre-1.17 Swift `lifetime_json`. `until` decodes with `JSONDecoder`'s
/// default date strategy, seconds since the reference date, which is how the
/// synthesized form wrote it. The codec's writer then takes it to the
/// millisecond (`ISO8601.epochMilliseconds`).
private enum LegacySwiftLifetimeCases: Decodable {
    case permanent
    case until(Date)
    case decayWindow(seconds: Int)
}

private struct LegacySwiftLifetime: Decodable {
    let lifetime: GrantLifetime
    init(from decoder: any Decoder) throws {
        switch try LegacySwiftLifetimeCases(from: decoder) {
        case .permanent: lifetime = .permanent
        case .until(let deadline): lifetime = .until(deadline)
        case .decayWindow(let seconds): lifetime = .decayWindow(seconds: seconds)
        }
    }
}

/// The pre-1.17 Rust `until` lifetime: the type-tagged form with the deadline
/// as Unix seconds.
private struct LegacyRustUntil: Decodable {
    let type: String
    let deadline: Double
}
#endif
