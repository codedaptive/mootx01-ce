// EstateCatalog+remove.swift
//
// Removing a registered estate from the catalog.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// Remove a registered estate from the catalog and save. Never touches the
    /// estate's files. A removed estate leaves the mounted list too.
    ///
    /// The refusals are `checkRemove(name:)`'s, in its order, and nothing is
    /// saved on a refusal:
    /// - `unknownName` when no registered record has the name.
    /// - `cannotRemoveActive` when that registered record is at the head. A
    ///   transient record of the same name at the head does not count.
    /// - `cannotRemoveLastRegistered` when it is the only registered record,
    ///   whatever transient record is at the head.
    public mutating func remove(name: String) throws {
        let index = try removablePosition(named: name)
        records.remove(at: index)
        mountedNames.removeAll { $0 == name }
        try save()
    }
}
