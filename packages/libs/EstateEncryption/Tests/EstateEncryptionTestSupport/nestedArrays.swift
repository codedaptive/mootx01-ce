// nestedArrays.swift
//
// Shared by the R-78 create and directory-scan tests.

import Foundation

/// `levels` empty arrays nested inside one another.
public func nestedArrays(_ levels: Int) -> String {
    String(repeating: "[", count: levels) + String(repeating: "]", count: levels)
}
