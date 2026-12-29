import Foundation
import LocusKit

public enum SignalScope: Codable, Sendable, Equatable {
    case estate
    case wing(String)
    case room(String)

    private enum CodingKeys: String, CodingKey { case estate, wing, room }
    /// Unlike a closed CodingKeys enum, this sees unknown object members too.
    private struct RawKey: CodingKey {
        let stringValue: String
        var intValue: Int? { nil }
        init?(stringValue: String) { self.stringValue = stringValue }
        init?(intValue: Int) { return nil }
    }

    public init(from decoder: any Decoder) throws {
        let raw = try decoder.container(keyedBy: RawKey.self)
        guard raw.allKeys.count == 1, let rawKey = raw.allKeys.first,
              let key = CodingKeys(rawValue: rawKey.stringValue) else {
            throw DecodingError.dataCorrupted(.init(
                codingPath: decoder.codingPath, debugDescription: "Signal scope requires exactly one scope key"))
        }
        let container = try decoder.container(keyedBy: CodingKeys.self)
        switch key {
        case .estate:
            guard try container.decode(Bool.self, forKey: .estate) else {
                throw DecodingError.dataCorruptedError(
                    forKey: .estate, in: container, debugDescription: "Estate scope must be true")
            }
            self = .estate
        case .wing: self = .wing(try container.decode(String.self, forKey: .wing))
        case .room: self = .room(try container.decode(String.self, forKey: .room))
        }
    }

    public func encode(to encoder: any Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        switch self {
        case .estate: try container.encode(true, forKey: .estate)
        case .wing(let id): try container.encode(id, forKey: .wing)
        case .room(let id): try container.encode(id, forKey: .room)
        }
    }
}
