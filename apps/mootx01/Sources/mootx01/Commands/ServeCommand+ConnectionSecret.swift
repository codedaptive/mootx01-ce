// ServeCommand+ConnectionSecret.swift
//
// The PostgreSQL connection secret a resident serve hands its daemon.

#if os(macOS)
import GeniusLocusKit

extension ServeCommand {
    static func connectionSecret(for backend: EstateBackend, inMemory: Bool) -> String? {
        guard !inMemory, case .postgresql(let connectionString) = backend else { return nil }
        return connectionString
    }
}
#endif
