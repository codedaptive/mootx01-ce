// HTTPServer+AdminEstateEntries.swift

import Foundation
import GeniusLocusKit
import LocusKit

extension HTTPServer {
    /// The admin estate rows: the default estate first, then every other estate the
    /// serve names, deduplicated by UUID and sorted by `uuidString`. An estate the kit
    /// holds that neither source names is not listed.
    ///
    /// The sources are the dispatcher's registered estates and each host in
    /// `estateHosts`. The default is seeded first so its handle wins over an equal
    /// UUID from another source; among hosts, the first one that serves an estate
    /// supplies its duty state.
    ///
    /// An estate the kit still holds reports the backend label and mount state the
    /// kit gives it (`storageBackend(for:)`: "SQLite", "PostgreSQL", "InMemory";
    /// `mountState(for:)`: "mounted", "quiesced", "draining"). An estate that is no
    /// longer open (its host closed it, its start failed, or it was closed under the
    /// dispatcher) reports "closed" for both. `dutyState` is the roster host's state,
    /// or "unhosted" when no host in this serve runs the estate.
    static func adminEstateEntries(
        kit: GeniusLocusKit,
        defaultHandle: EstateHandle,
        registered: [EstateHandle],
        estateHosts: [EstateHostStatus]
    ) async -> [ARIAAdminEstateEntry] {
        // Every estate this serve names, keyed by UUID.
        var named: [UUID: EstateHandle] = [defaultHandle.estateUUID: defaultHandle]
        for handle in registered where named[handle.estateUUID] == nil {
            named[handle.estateUUID] = handle
        }
        var rostered: [UUID: EstateDutyState] = [:]
        for status in estateHosts {
            let uuid = status.handle.estateUUID
            if named[uuid] == nil { named[uuid] = status.handle }
            if rostered[uuid] == nil { rostered[uuid] = status.dutyState }
        }

        // The default first, then the rest in ascending uuidString order.
        let others = named.values
            .filter { $0.estateUUID != defaultHandle.estateUUID }
            .sorted { $0.estateUUID.uuidString < $1.estateUUID.uuidString }

        var entries: [ARIAAdminEstateEntry] = []
        for handle in [defaultHandle] + others {
            let dutyState = rostered[handle.estateUUID] ?? .unhosted
            // Both kit reads are nil once the estate is no longer open. A kit that
            // answers only one of the two is treated as closed too, so an entry
            // never mixes a live label with a closed one.
            let backend = await kit.storageBackend(for: handle)?.rawValue
            let mountState = await kit.mountState(for: handle)?.rawValue
            let entry: ARIAAdminEstateEntry
            if let backend, let mountState {
                entry = ARIAAdminEstateEntry(
                    estateUUID: handle.estateUUID.uuidString,
                    estateName: handle.estateName,
                    kind: "GLK",
                    backend: backend,
                    mountState: mountState,
                    dutyState: dutyState.rawValue
                )
            } else {
                entry = ARIAAdminEstateEntry(
                    estateUUID: handle.estateUUID.uuidString,
                    estateName: handle.estateName,
                    kind: "GLK",
                    backend: "closed",
                    mountState: "closed",
                    dutyState: dutyState.rawValue
                )
            }
            entries.append(entry)
        }
        return entries
    }
}
