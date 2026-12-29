import Foundation

/// The byte count of the file at `path`, or nil when nothing is there.
public func byteCount(atPath path: String) -> Int? {
    guard FileManager.default.fileExists(atPath: path) else { return nil }
    return (try? Data(contentsOf: URL(fileURLWithPath: path)))?.count
}
