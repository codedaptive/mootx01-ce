extension SQLiteBackend {
    static func volumeDirectory(forDatabaseAt path: String) -> String? {
        guard !path.isEmpty, !path.hasPrefix(":memory:") else { return nil }
        let bytes = Array(path.utf8)
        let rooted = bytes[0] == slash
        let bodyStart = bodyStartIndex(of: bytes, rooted: rooted)
        let last = trimmingSkippedComponents(bytes, end: bytes.count, bodyStart: bodyStart)
        guard last > bodyStart else { return rooted ? nil : "." }
        let separator = bytes[bodyStart..<last].lastIndex(of: slash) ?? bodyStart
        let end = trimmingSkippedComponents(bytes, end: separator, bodyStart: bodyStart)
        return end == 0 ? "." : String(decoding: bytes[..<end], as: UTF8.self)
    }

    private static let slash = UInt8(ascii: "/")

    private static func bodyStartIndex(of bytes: [UInt8], rooted: Bool) -> Int {
        if rooted { return 1 }
        let leadingDot = bytes[0] == UInt8(ascii: ".") && (bytes.count == 1 || bytes[1] == slash)
        return leadingDot ? 1 : 0
    }

    private static func trimmingSkippedComponents(_ bytes: [UInt8], end: Int, bodyStart: Int) -> Int {
        var end = end
        while end > bodyStart {
            let separator = bytes[bodyStart..<end].lastIndex(of: slash)
            let component = bytes[(separator.map { $0 + 1 } ?? bodyStart)..<end]
            guard component.isEmpty || component.elementsEqual([UInt8(ascii: ".")]) else { return end }
            end = separator ?? bodyStart
        }
        return end
    }
}
