import Foundation

extension DescriptorWholeNumberPrepass {
    struct Scanner {
        private struct PathKey: CodingKey {
            let stringValue: String
            let intValue: Int?
            init(stringValue: String) { (self.stringValue, intValue) = (stringValue, nil) }
            init(intValue: Int) { (stringValue, self.intValue) = ("Index \(intValue)", intValue) }
        }

        private struct Frame {
            let isObject: Bool
            let place: Place?
            var count = 0
            var memberName = ""
            var key: PathKey { isObject ? PathKey(stringValue: memberName) : PathKey(intValue: count - 1) }
        }

        private let bytes: [UInt8]
        private var index = 0
        private var frames: [Frame] = []
        private var output = Data()
        private var copiedThrough = 0

        init(bytes: [UInt8]) {
            self.bytes = bytes
        }

        mutating func canonicalize(from place: Place) throws -> Data {
            try readValue(at: place)
            while let frame = frames.last {
                try step(in: frame)
            }
            skipWhitespace()
            guard index == bytes.count else { throw malformed() }
            output.append(contentsOf: bytes[copiedThrough...])
            return output
        }

        private mutating func step(in frame: Frame) throws {
            skipWhitespace()
            if take(frame.isObject ? UInt8(ascii: "}") : UInt8(ascii: "]")) {
                frames.removeLast()
                return
            }
            if frame.count > 0 { try require(UInt8(ascii: ",")) }
            frames[frames.count - 1].count += 1
            guard frame.isObject else {
                try readValue(at: frame.place?.element)
                return
            }
            skipWhitespace()
            let key = try readString()
            skipWhitespace()
            try require(UInt8(ascii: ":"))
            guard let place = frame.place else { return try readValue(at: nil) }
            let name = try Self.unescape(key)
            frames[frames.count - 1].memberName = name
            try readValue(at: place.member(name))
        }

        private mutating func readValue(at place: Place?) throws {
            skipWhitespace()
            guard index < bytes.count else { throw malformed() }
            switch bytes[index] {
            case UInt8(ascii: "{"):
                index += 1
                frames.append(Frame(isObject: true, place: place))
            case UInt8(ascii: "["):
                index += 1
                frames.append(Frame(isObject: false, place: place))
            case UInt8(ascii: "\""): _ = try readString()
            case UInt8(ascii: "-"), UInt8(ascii: "0")...UInt8(ascii: "9"): try readNumber(at: place)
            case UInt8(ascii: "t"): try readLiteral("true")
            case UInt8(ascii: "f"): try readLiteral("false")
            case UInt8(ascii: "n"): try readLiteral("null")
            default: throw malformed()
            }
        }

        private mutating func readNumber(at place: Place?) throws {
            let start = index
            while index < bytes.count, Self.isNumberByte(bytes[index]) { index += 1 }
            guard case .wholeNumber(let field)? = place else { return }
            do {
                let value = try DescriptorWholeNumber.read(bytes[start..<index])
                output.append(contentsOf: bytes[copiedThrough..<start])
                output.append(contentsOf: String(value).utf8)
                copiedThrough = index
            } catch {
                throw DecodingError.dataCorrupted(
                    .init(codingPath: frames.map(\.key), debugDescription: "\(field) refused: \(error)"))
            }
        }

        private mutating func readString() throws -> ArraySlice<UInt8> {
            let start = index
            try require(UInt8(ascii: "\""))
            while index < bytes.count {
                let byte = bytes[index]
                index += byte == UInt8(ascii: "\\") ? 2 : 1
                if byte == UInt8(ascii: "\"") { return bytes[start..<index] }
            }
            throw malformed()
        }

        private mutating func readLiteral(_ literal: String) throws {
            for byte in literal.utf8 { try require(byte) }
        }

        private mutating func skipWhitespace() {
            while index < bytes.count {
                switch bytes[index] {
                case 0x20, 0x09, 0x0A, 0x0D: index += 1
                default: return
                }
            }
        }

        private mutating func take(_ byte: UInt8) -> Bool {
            guard index < bytes.count, bytes[index] == byte else { return false }
            index += 1
            return true
        }

        private mutating func require(_ byte: UInt8) throws {
            guard take(byte) else { throw malformed() }
        }

        private func malformed() -> DecodingError {
            .dataCorrupted(.init(codingPath: [], debugDescription: "malformed JSON at byte \(min(index, bytes.count))"))
        }

        private static func unescape(_ quoted: ArraySlice<UInt8>) throws -> String {
            guard quoted.contains(UInt8(ascii: "\\")) else {
                return String(decoding: quoted.dropFirst().dropLast(), as: UTF8.self)
            }
            return try JSONDecoder().decode(String.self, from: Data(quoted))
        }

        private static func isNumberByte(_ byte: UInt8) -> Bool {
            switch byte {
            case UInt8(ascii: "0")...UInt8(ascii: "9"), UInt8(ascii: "-"), UInt8(ascii: "+"),
                 UInt8(ascii: "."), UInt8(ascii: "e"), UInt8(ascii: "E"): true
            default: false
            }
        }
    }
}
