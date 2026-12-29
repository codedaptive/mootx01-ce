// TopologyWireSpelling+Trust.swift
//
// The topology wire's spelling of a drawer's trust, read by the snapshot nodes and `TopologyInputsToken`.

import LocusKit

extension TopologyWireSpelling {
    static func trust(_ trust: Trust) -> String {
        switch trust {
        case .verbatim: "verbatim"
        case .observed: "observed"
        case .imported: "imported"
        case .canonical: "canonical"
        case .derived: "derived"
        case .proposed: "proposed"
        case .ambient: "ambient"
        }
    }
}
