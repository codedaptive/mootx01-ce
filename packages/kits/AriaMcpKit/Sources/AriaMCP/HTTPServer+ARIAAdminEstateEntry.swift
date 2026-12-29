// HTTPServer+ARIAAdminEstateEntry.swift

import AriaMCPWire
import ServingLib

extension HTTPServer {
    /// Admin estate entry. Field `estateName` (not `name`) matches moot-mgr's
    /// `EstateAdminEntry.estateName` and the app.js `entry.estateName` binding.
    /// `dutyState` is the EstateHost duty word, or `unhosted` for an estate no
    /// host in this serve runs; the words are the fixture's `dutyStates`.
    struct ARIAAdminEstateEntry: Codable, Sendable {
        let estateUUID: String
        let estateName: String
        let kind: String
        let backend: String
        let mountState: String
        let dutyState: String

        /// The entry as a JSON-RPC `result` member. It carries the same six keys the
        /// admin body's Codable encoding writes, so the two listings share one shape.
        var jsonValue: JSONValue {
            .object([
                "estateUUID": .string(estateUUID),
                "estateName": .string(estateName),
                "kind": .string(kind),
                "backend": .string(backend),
                "mountState": .string(mountState),
                "dutyState": .string(dutyState),
            ])
        }
    }
}
