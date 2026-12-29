import Foundation

/// The sorted names of the entries in `dir`. Comparing the listing before and after a call shows
/// whether the call left or removed any entry, whatever its name.
public func directoryEntries(_ dir: URL) throws -> [String] {
    try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted()
}
