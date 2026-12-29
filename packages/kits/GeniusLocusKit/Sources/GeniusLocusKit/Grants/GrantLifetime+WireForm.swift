import Foundation
import PersistenceKit

extension GrantLifetime {
    /// Decodes the type-tagged wire form (`GrantWireForm`). A numeric `until`
    /// deadline is the pre-1.17 Rust form and throws `LegacyForm`; a deadline
    /// that is not the codec's canonical millisecond text does not decode.
    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: GrantWireForm.Key.self)
        let tag = try GrantWireForm.tag(of: c, legacyKeys: GrantWireForm.legacyLifetimeKeys) { tag in
            switch tag {
            case "permanent": return []
            case "until": return ["deadline"]
            case "decayWindow": return ["seconds"]
            default: return nil
            }
        }
        switch tag {
        case "until":
            guard let text = try? c.decode(String.self, forKey: .init("deadline")) else {
                if (try? c.decode(Double.self, forKey: .init("deadline"))) != nil { throw GrantWireForm.LegacyForm() }
                throw GrantWireForm.corrupt(c, "until deadline is not text")
            }
            // Canonical text only: the instant must print back to the same
            // bytes, so both ports read one text per instant.
            guard let deadline = ISO8601.date(from: text), ISO8601.string(from: deadline) == text else {
                throw GrantWireForm.corrupt(c, "until deadline '\(text)' is not YYYY-MM-DDTHH:MM:SS.fffZ")
            }
            self = .until(deadline)
        case "decayWindow": self = .decayWindow(seconds: try c.decode(Int.self, forKey: .init("seconds")))
        default: self = .permanent
        }
    }

    /// Encodes the type-tagged wire form. Key order is the encoder's; the
    /// grants table is written through `GrantWireForm.json(_:)`, which fixes it.
    public func encode(to encoder: any Encoder) throws {
        var c = encoder.container(keyedBy: GrantWireForm.Key.self)
        switch self {
        case .permanent:
            try c.encode("permanent", forKey: .init("type"))
        case .until(let deadline):
            try c.encode("until", forKey: .init("type"))
            try c.encode(ISO8601.string(from: deadline), forKey: .init("deadline"))
        case .decayWindow(let seconds):
            try c.encode("decayWindow", forKey: .init("type"))
            try c.encode(seconds, forKey: .init("seconds"))
        }
    }
}
