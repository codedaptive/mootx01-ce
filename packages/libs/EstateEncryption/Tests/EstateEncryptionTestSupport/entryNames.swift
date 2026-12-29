import Foundation

/// The sorted direct entry names of `dir`, so a refusal or a read-only check can prove it added
/// or removed none.
public func entryNames(_ dir: URL) throws -> [String] {
    try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted()
}
