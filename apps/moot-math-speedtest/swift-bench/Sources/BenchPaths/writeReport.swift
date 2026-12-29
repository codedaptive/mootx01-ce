// BenchPaths/writeReport.swift
//
// Encodes and writes a bench report, mapping a failure to its exit code and
// diagnostic; used by fdc-bench.

import Foundation

/// Returns nil after encoding and writing the report, or the failure diagnostic and exit code.
/// Exit 1 is a runtime failure to encode or write the output; exit 2 is reserved for usage errors.
/// - Parameter write: writes the encoded bytes to the destination. The default writes the file
///   with `writeReportFile`; tests pass their own to control the outcome without a filesystem.
public func writeReport(
    tool: String, to destination: String, encode: () throws -> Data,
    write: (Data, String) throws -> Void = writeReportFile
) -> ReportWriteFailure? {
    do {
        try write(try encode(), destination)
        return nil
    } catch {
        return ReportWriteFailure(
            exitCode: 1,
            message: cannotWriteMessage(tool: tool, destination: destination, error: error))
    }
}
