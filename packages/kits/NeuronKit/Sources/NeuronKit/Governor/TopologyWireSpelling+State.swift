// TopologyWireSpelling+State.swift
//
// The topology wire's spelling of a drawer's state, read by the snapshot nodes and `TopologyInputsToken`.

import LocusKit

extension TopologyWireSpelling {
    static func state(_ state: State) -> String {
        switch state {
        case .active: "active"
        case .pending: "pending"
        case .contested: "contested"
        case .accepted: "accepted"
        case .superseded: "superseded"
        case .decayed: "decayed"
        case .withdrawn: "withdrawn"
        case .expired: "expired"
        case .rejected: "rejected"
        case .tombstoned: "tombstoned"
        }
    }
}
