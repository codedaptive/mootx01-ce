// ManagerLanePortFile.swift
//
// Reads the daemon's published manager-lane port file. A valid file is decimal
// digits and an optional newline, so it is never longer than `maximumBytes`;
// reading stops one byte past that, so a large or endless file at that path
// costs moot-mgr at most that many bytes.

import Foundation

enum ManagerLanePortFile {
    /// Room for a five-digit port with leading zeros and a newline.
    static let maximumBytes = 16

    /// The port in `data`: decimal digits and an optional newline, a nonzero
    /// UInt16. More than `maximumBytes`, empty, zero or anything else is nil.
    static func port(from data: Data) -> UInt16? {
        guard data.count <= maximumBytes else { return nil }
        var text = String(decoding: data, as: UTF8.self)
        if text.hasSuffix("\n") { text.removeLast() }
        guard !text.isEmpty, text.utf8.allSatisfy({ (UInt8(ascii: "0")...UInt8(ascii: "9")).contains($0) }),
              let port = UInt16(text), port != 0 else { return nil }
        return port
    }

    /// The port in the file at `url`, reading at most `maximumBytes + 1` bytes.
    /// A file that is absent or cannot be read is nil.
    static func read(at url: URL) -> UInt16? {
        guard let handle = try? FileHandle(forReadingFrom: url) else { return nil }
        defer { try? handle.close() }
        guard let data = try? handle.read(upToCount: maximumBytes + 1) else { return nil }
        return port(from: data)
    }
}
