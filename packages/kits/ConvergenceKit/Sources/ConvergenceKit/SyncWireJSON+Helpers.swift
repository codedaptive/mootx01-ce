import Foundation

extension SyncWireJSON {
    static func readNumber(in bytes: [UInt8], at index: inout Int) throws {
        if index < bytes.count, bytes[index] == 45 { index += 1 }
        guard index < bytes.count else { throw invalidJSON() }
        if bytes[index] == 48 {
            index += 1
        } else {
            guard bytes[index] >= 49, bytes[index] <= 57 else { throw invalidJSON() }
            while index < bytes.count, isDigit(bytes[index]) { index += 1 }
        }
        if index < bytes.count, bytes[index] == 46 {
            index += 1
            let start = index
            while index < bytes.count, isDigit(bytes[index]) { index += 1 }
            guard index > start else { throw invalidJSON() }
        }
        if index < bytes.count, bytes[index] == 101 || bytes[index] == 69 {
            index += 1
            if index < bytes.count, bytes[index] == 43 || bytes[index] == 45 { index += 1 }
            let start = index
            while index < bytes.count, isDigit(bytes[index]) { index += 1 }
            guard index > start else { throw invalidJSON() }
        }
    }

    private static func isDigit(_ byte: UInt8) -> Bool { byte >= 48 && byte <= 57 }

    static func refusal(_ message: String) -> DecodingError {
        .dataCorrupted(.init(codingPath: [], debugDescription: message))
    }

    static func invalidJSON() -> DecodingError { refusal("Malformed sync wire JSON") }
}
