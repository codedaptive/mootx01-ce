import Foundation

public enum JSONDuplicateKey {
    public static func first(in data: Data) -> String? {
        let bytes = Array(data)
        var objects: [Set<Data>] = []
        var duplicate: String?
        var previous: UInt8 = 0
        var cursor = 0
        while cursor < bytes.count {
            let byte = bytes[cursor]
            cursor += 1
            switch byte {
            case 9, 10, 13, 32: continue
            case UInt8(ascii: "{"):
                objects.append([])
            case UInt8(ascii: "}"), UInt8(ascii: "]"):
                guard previous != UInt8(ascii: ",") else { return nil }
                if byte == UInt8(ascii: "}") { _ = objects.popLast() }
            case UInt8(ascii: "\""):
                let start = cursor - 1
                guard let end = endOfString(bytes, from: cursor) else { return nil }
                cursor = end
                if duplicate == nil, !objects.isEmpty, isKey(bytes, after: end) {
                    guard let key = try? JSONDecoder().decode(String.self, from: Data(bytes[start..<end])) else {
                        return nil
                    }
                    if !objects[objects.count - 1].insert(Data(key.utf8)).inserted { duplicate = key }
                }
            default: break
            }
            previous = byte
        }
        guard let duplicate, (try? JSONSerialization.jsonObject(with: data)) != nil else { return nil }
        return duplicate
    }

    private static func endOfString(_ bytes: [UInt8], from start: Int) -> Int? {
        var cursor = start
        while cursor < bytes.count {
            switch bytes[cursor] {
            case UInt8(ascii: "\""): return cursor + 1
            case UInt8(ascii: "\\"): cursor += 2
            default: cursor += 1
            }
        }
        return nil
    }

    private static func isKey(_ bytes: [UInt8], after end: Int) -> Bool {
        bytes[end...].first { ![9, 10, 13, 32].contains($0) } == UInt8(ascii: ":")
    }
}
