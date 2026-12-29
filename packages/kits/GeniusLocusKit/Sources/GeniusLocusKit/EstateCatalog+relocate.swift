// EstateCatalog+relocate.swift
//
// Recording a registered estate's new directory.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// Change where a registered estate's directory is and save. Records
    /// only; the caller is responsible for the estate's files having moved.
    /// The backend is unchanged.
    public mutating func relocate(name: String, to directory: URL) throws {
        guard let index = registeredPosition(named: name) else {
            throw EstateCatalogError.unknownName(name)
        }
        try Self.refuseInsideInstallTree(directory)
        records[index] = EstateRecord(name: name, directory: directory, backend: records[index].backend)
        try save()
    }
}
