import Foundation

/// The sorted direct entry names of `dir`: `entryNames(_:)` under the name the guard and
/// pre-encryption tests read it by.
public func listing(of dir: URL) throws -> [String] {
    try entryNames(dir)
}
