// BenchPaths/defaultResultsDir.swift
//
// The dated results folder every Swift bench executable writes to by default.

import Foundation

/// Returns the default results directory for a bench run:
/// `apps/moot-math-speedtest/results/<date>-<hardware-tag>`.
///
/// This is the folder the README and `submit-results.sh` name, so a bare run
/// of any binary lands beside the tracked result sets. `#filePath` is used
/// rather than `#file` because under Swift 6 `#file` is the module-relative
/// form `Module/File.swift`.
///
/// A source path that fails the `laneRoot(sourceFile:)` shape check is a
/// programming error in the calling executable, so it stops the run rather
/// than writing results to a guessed location.
///
/// - Parameters:
///   - sourceFile: the caller's `#filePath`.
///   - date: the UTC run date, `yyyy-MM-dd`.
///   - hardwareTag: the `Hardware.tag()` slug.
/// - Returns: the absolute directory path; nothing is created on disk.
public func defaultResultsDir(sourceFile: String, date: String, hardwareTag: String) -> String {
    guard let root = laneRoot(sourceFile: sourceFile) else {
        fatalError("BenchPaths: \(sourceFile) is not swift-bench/Sources/<Target>/<file>.swift")
    }
    return root
        .appendingPathComponent("results")
        .appendingPathComponent("\(date)-\(hardwareTag)")
        .path
}
