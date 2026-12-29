// BenchPaths/defaultResultsFile.swift
//
// The default output file of the Swift benches that write a single file.

import Foundation

/// Returns the default output file of a bench run that writes one file:
/// `apps/moot-math-speedtest/results/<date>-<hardware-tag>/<fileName>`.
///
/// Used by `ml-bench`, `catalog-bench` and `fdc-bench`; the directory is the
/// one `defaultResultsDir` names. The file's directory is not created here;
/// the caller creates it before writing.
///
/// - Parameters:
///   - sourceFile: the caller's `#filePath` (see `defaultResultsDir`).
///   - date: the UTC run date, `yyyy-MM-dd`.
///   - hardwareTag: the `Hardware.tag()` slug.
///   - fileName: the executable's result file name, such as `fdc-swift.json`.
public func defaultResultsFile(
    sourceFile: String, date: String, hardwareTag: String, fileName: String
) -> String {
    URL(fileURLWithPath: defaultResultsDir(
        sourceFile: sourceFile, date: date, hardwareTag: hardwareTag))
        .appendingPathComponent(fileName)
        .path
}
