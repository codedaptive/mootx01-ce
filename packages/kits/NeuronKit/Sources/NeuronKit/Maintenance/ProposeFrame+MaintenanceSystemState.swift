// ProposeFrame+MaintenanceSystemState.swift
//
// Which maintenance proposals target the estate's own state rather than a
// drawer (read by `EstateMaintenanceSink.propose(_:now:)`). Rust twin:
// `is_system_state_kind`.

import Foundation
import GeniusLocusKit

extension ProposeFrame {
    /// True when the frame's target is a system-state key, not a drawer id:
    /// a by-reference drift key (`.byReferenceDrift`) or an audit-integrity
    /// key (the daemon files those as `.other("audit_integrity")`; any
    /// `.other` label counts). Such frames are filed through
    /// `GeniusLocusKit.proposeSystemState`, which looks up no drawer.
    var isMaintenanceSystemState: Bool {
        switch kind {
        case .byReferenceDrift, .other:
            return true
        default:
            return false
        }
    }
}
