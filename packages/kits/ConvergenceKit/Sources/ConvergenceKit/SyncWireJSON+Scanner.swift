import Foundation

extension SyncWireJSON {
    enum State: Equatable {
        case objectFirstKey, objectKey, objectColon, objectValue, objectNext
        case arrayFirstValue, arrayValue, arrayNext
    }

    struct Frame {
        var state: State
        var key = ""
        var hasTimestampKind = false
        var payloadIndices: [Int] = []
    }

    enum Token: Equatable {
        case string(String), number(Range<Int>), other
    }

    struct Payload {
        let range: Range<Int>
        var canonical: [UInt8]?
    }

    struct Scanner {
        let bytes: [UInt8]
        var index = 0
        // Explicit frames avoid call-stack growth from untrusted JSON nesting.
        // SyncValueBox's existing array-depth cap still runs during decoding.
        var frames: [Frame] = []
        var payloads: [Payload] = []

        mutating func canonicalize() throws -> Data {
            skipWhitespace()
            _ = try readValue()
            while !frames.isEmpty {
                skipWhitespace()
                let current = frames.count - 1
                switch frames[current].state {
                case .objectFirstKey, .objectKey:
                    if frames[current].state == .objectFirstKey, take(125) {
                        try closeObject()
                    } else {
                        frames[current].key = try readString()
                        frames[current].state = .objectColon
                    }
                case .objectColon:
                    try require(58)
                    frames[current].state = .objectValue
                case .objectValue:
                    let key = frames[current].key
                    frames[current].state = .objectNext
                    let token = try readValue()
                    if key == "kind", case .string("timestamp") = token {
                        frames[current].hasTimestampKind = true
                    }
                    if key == "payload", case .number(let range) = token {
                        frames[current].payloadIndices.append(payloads.count)
                        payloads.append(Payload(range: range))
                    }
                case .objectNext:
                    if take(44) {
                        frames[current].state = .objectKey
                    } else {
                        try require(125)
                        try closeObject()
                    }
                case .arrayFirstValue, .arrayValue:
                    if frames[current].state == .arrayFirstValue, take(93) {
                        frames.removeLast()
                    } else {
                        frames[current].state = .arrayNext
                        _ = try readValue()
                    }
                case .arrayNext:
                    if take(44) {
                        frames[current].state = .arrayValue
                    } else {
                        try require(93)
                        frames.removeLast()
                    }
                }
            }
            skipWhitespace()
            guard index == bytes.count else { throw SyncWireJSON.invalidJSON() }

            // Candidates are recorded in source order, but judged at object close
            // so payload-before-kind and every duplicate payload are handled.
            // A second linear copy applies replacements without reserializing JSON.
            var result = Data()
            var copiedThrough = 0
            for payload in payloads {
                guard let canonical = payload.canonical else { continue }
                result.append(contentsOf: bytes[copiedThrough..<payload.range.lowerBound])
                result.append(contentsOf: canonical)
                copiedThrough = payload.range.upperBound
            }
            result.append(contentsOf: bytes[copiedThrough...])
            return result
        }

        mutating func closeObject() throws {
            let frame = frames.removeLast()
            guard frame.hasTimestampKind else { return }
            for payloadIndex in frame.payloadIndices {
                let seconds = try SyncWireJSON.timestampSeconds(bytes[payloads[payloadIndex].range])
                payloads[payloadIndex].canonical = Array(String(seconds).utf8)
            }
        }

        mutating func readValue() throws -> Token {
            guard index < bytes.count else { throw SyncWireJSON.invalidJSON() }
            switch bytes[index] {
            case 123:
                index += 1
                frames.append(Frame(state: .objectFirstKey))
            case 91:
                index += 1
                frames.append(Frame(state: .arrayFirstValue))
            case 34:
                return .string(try readString())
            case 45, 48...57:
                let start = index
                try SyncWireJSON.readNumber(in: bytes, at: &index)
                return .number(start..<index)
            case 116:
                try readLiteral("true")
            case 102:
                try readLiteral("false")
            case 110:
                try readLiteral("null")
            default:
                throw SyncWireJSON.invalidJSON()
            }
            return .other
        }
    }
}
