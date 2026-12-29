import Foundation

public struct CanonicalEncoder: Sendable {

    public private(set) var bytes: [UInt8] = []

    public init() {}

    public mutating func appendString(_ value: String) {
        appendBytes(Array(value.utf8))
    }

    public mutating func appendBytes(_ value: [UInt8]) {
        appendUInt32(UInt32(value.count))
        bytes.append(contentsOf: value)
    }

    public mutating func appendUInt64(_ value: UInt64) {
        for shift in stride(from: 56, through: 0, by: -8) {
            bytes.append(UInt8(truncatingIfNeeded: value >> UInt64(shift)))
        }
    }

    public mutating func appendUInt32(_ value: UInt32) {
        for shift in stride(from: 24, through: 0, by: -8) {
            bytes.append(UInt8(truncatingIfNeeded: value >> UInt32(shift)))
        }
    }

    public mutating func appendUInt16(_ value: UInt16) {
        bytes.append(UInt8(truncatingIfNeeded: value >> 8))
        bytes.append(UInt8(truncatingIfNeeded: value))
    }

    public mutating func appendUUID(_ value: UUID) {
        let u = value.uuid
        bytes.append(contentsOf: [
            u.0, u.1, u.2, u.3, u.4, u.5, u.6, u.7,
            u.8, u.9, u.10, u.11, u.12, u.13, u.14, u.15,
        ])
    }

    public mutating func appendCapabilities(_ values: [String]) {
        let sorted = values.sorted()
        appendUInt32(UInt32(sorted.count))
        for value in sorted {
            appendString(value)
        }
    }

    public mutating func appendSortedMap(_ map: [String: UInt64]) {
        let sorted = map.sorted { $0.key < $1.key }
        appendUInt32(UInt32(sorted.count))
        for (key, value) in sorted {
            appendString(key)
            appendUInt64(value)
        }
    }
}
