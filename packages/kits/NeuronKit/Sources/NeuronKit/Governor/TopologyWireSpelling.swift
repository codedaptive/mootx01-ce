// TopologyWireSpelling.swift
//
// The one spelling of LocusKit's tunnel and sensitivity enums on the topology wire and in `TopologyInputsToken`.
// Drawer trust, state and confidence are spelled in TopologyWireSpelling+Trust.swift, +State.swift and +Confidence.swift.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

// MARK: - Topology wire spellings

/// The one place the topology snapshot and its inputs token spell LocusKit's
/// tunnel and sensitivity enums. Both read these, so a spelling change moves
/// the wire and the fingerprint together. The switches are exhaustive, so a new
/// LocusKit case fails to compile here instead of reaching the wire unspelled.
enum TopologyWireSpelling {
    static func kind(_ kind: TunnelKind) -> String {
        switch kind {
        case .supersedes: "supersedes"
        case .references: "references"
        case .blocks: "blocks"
        case .validates: "validates"
        case .contradicts: "contradicts"
        case .derivesFrom: "derivesFrom"
        case .covers: "covers"
        case .elaborates: "elaborates"
        case .respondsTo: "respondsTo"
        case .parent: "parent"
        }
    }

    static func lifecycle(_ lifecycle: TunnelLifecycle) -> String {
        switch lifecycle {
        case .active: "active"
        case .proposed: "proposed"
        case .superseded: "superseded"
        case .withdrawn: "withdrawn"
        }
    }

    static func strength(_ strength: TunnelStrength) -> String {
        switch strength {
        case .weak: "weak"
        case .normal: "normal"
        case .strong: "strong"
        case .loadBearing: "loadBearing"
        }
    }

    static func sensitivity(_ sensitivity: AdjectiveSensitivity) -> String {
        switch sensitivity {
        case .normal: "normal"
        case .elevated: "elevated"
        case .restricted: "restricted"
        case .secret: "secret"
        }
    }

    /// The tunnel's adjective sensitivity (bits 6-11) read UP to the nearest
    /// declared tier, as `Drawer.adjectiveSensitivityReadUp` reads a drawer.
    /// `Tunnel.adjectiveSensitivity` is not used: it reads every off-tier raw
    /// as secret, where the snapshot shows the tier at or above the raw.
    static func readUp(_ tunnel: Tunnel) -> AdjectiveSensitivity {
        AdjectiveSensitivity.upward(raw: (tunnel.adjectiveBitmap >> 6) & 0x3F)
    }
}
