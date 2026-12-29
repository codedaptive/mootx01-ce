// EstateCatalog+register.swift
//
// Registering an estate.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// Register an estate under this name and save. The duplicate check counts
    /// registered records only: a name only a transient record carries is free.
    public mutating func register(name: String, directory: URL, backend: EstateBackend = .sqlite) throws {
        guard Self.isValidName(name) else { throw EstateCatalogError.invalidName(name) }
        guard registeredPosition(named: name) == nil else { throw EstateCatalogError.duplicateName(name) }
        try Self.refuseInsideInstallTree(directory)
        records.append(EstateRecord(name: name, directory: directory, kind: .registered, backend: backend))
        try save()
    }

    /// Register from the same `<value>` shape `--db` takes: a bare name lands
    /// at `<default location>/<name>/`, a pathname at `path/name/`.
    public mutating func register(_ value: String) throws {
        let selector = try EstateSelector(value)
        try register(name: selector.name,
                     directory: selector.directory ?? directory(forBareName: selector.name))
    }
}
