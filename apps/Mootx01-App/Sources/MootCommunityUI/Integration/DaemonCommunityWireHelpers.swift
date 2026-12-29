import Foundation
import MootCommunityGateway
import ServingLib

// MARK: - Strict wire helpers

func uuid(_ value: JSONValue?) -> UUID? {
    value?.stringValue.flatMap(UUID.init(uuidString:))
}

func date(_ value: JSONValue?) -> Date? {
    guard let raw = value?.stringValue else { return nil }
    return ISO8601DateFormatter().date(from: raw)
}

func url(_ value: JSONValue?) -> URL? {
    guard let raw = value?.stringValue else { return nil }
    return URL(string: raw)
}

func int(_ value: JSONValue?) -> Int? {
    guard let raw = value?.integerValue else { return nil }
    return Int(exactly: raw)
}

func all<T>(_ values: [JSONValue], transform: (JSONValue) -> T?) -> [T]? {
    let converted = values.compactMap(transform)
    return converted.count == values.count ? converted : nil
}
