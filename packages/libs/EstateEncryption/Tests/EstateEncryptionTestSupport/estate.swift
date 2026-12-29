// estate.swift
//
// Shared by the pre-encryption orphan tests (R-93).

import Foundation

/// The canonical estate URL inside `dir`.
public func estate(in dir: URL) -> URL {
    dir.appendingPathComponent(canonicalName)
}
