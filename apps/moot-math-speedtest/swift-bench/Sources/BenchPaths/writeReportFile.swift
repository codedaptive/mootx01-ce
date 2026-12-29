// BenchPaths/writeReportFile.swift
//
// The atomic file write behind `writeReport`.

import Foundation

/// Creates the folder above `destination` (and any missing ancestors), then writes `data` there atomically.
public func writeReportFile(_ data: Data, to destination: String) throws {
    let url = URL(fileURLWithPath: destination)
    try FileManager.default.createDirectory(
        at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    try data.write(to: url, options: .atomic)
}
