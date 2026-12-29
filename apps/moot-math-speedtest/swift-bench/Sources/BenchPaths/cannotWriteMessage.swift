// BenchPaths/cannotWriteMessage.swift
//
// The stderr diagnostic for a report that could not be written.

/// The stderr line a bench prints when it cannot write `destination`, without the newline: "<tool>: cannot write <destination>: <error>".
public func cannotWriteMessage(tool: String, destination: String, error: any Error) -> String {
    "\(tool): cannot write \(destination): \(error)"
}
