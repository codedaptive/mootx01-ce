// seamBytes.swift
//
// Shared by SwapSeamTests.swift and SwapSeamTests+CanonicalWatch.swift (unit).

import Foundation

/// The bytes at `url`, or nil when nothing readable is there.
public func seamBytes(_ url: URL) -> Data? {
    try? Data(contentsOf: url)
}
