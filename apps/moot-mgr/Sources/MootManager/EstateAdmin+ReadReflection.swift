// EstateAdmin+ReadReflection.swift
//
// EstateAdmin's read reflection: the hosted estates for GET /api/estates.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

extension EstateAdmin {
    // MARK: - Read reflection

    /// Snapshot the hosted estates for the read plane's Estates view.
    ///
    /// One entry per hosted estate with its identity, kind, backend, and current
    /// GLK mount state. Sorted by UUID so the wire output is byte-stable.
    ///
    /// - Returns: The admin read payload (empty when nothing is hosted).
    public func payload() async -> EstateAdminPayload {
        var entries: [EstateAdminEntry] = []
        for (uuid, prov) in hosted {
            let state = await kit.mountState(for: prov.handle) ?? .mounted
            entries.append(EstateAdminEntry(
                estateUUID: uuid,
                estateName: prov.handle.estateName,
                kind: prov.kind.rawValue,
                backend: prov.backend.rawValue,
                mountState: state.rawValue
            ))
        }
        entries.sort { $0.estateUUID < $1.estateUUID }
        return EstateAdminPayload(hosted: entries)
    }
}
