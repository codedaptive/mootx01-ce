// AutonomicGovernorDefaultTopologyCadence.swift
//
// The default topology snapshot cadence of `AutonomicGovernor.init` (AutonomicGovernor.swift).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

/// Read the topology snapshot cadence from the environment.
///
/// `MOOTX01_TOPOLOGY_CADENCE_SECONDS` controls how often the governor recomputes
/// and stores the topology snapshot. Default 300 s (5 min). The env value is
/// multiplied by 1 000 to match the millisecond resolution used throughout the
/// governor tick machinery. Invalid or absent values fall back silently to the default.
///
/// This is a free function (not a method) so it can be referenced in a default
/// argument of `AutonomicGovernor.init` without the Swift restriction on
/// referencing `self` or `Self` in default argument expressions.
public func autonomicGovernorDefaultTopologyCadenceMs() -> Int {
    guard let raw = ProcessInfo.processInfo.environment["MOOTX01_TOPOLOGY_CADENCE_SECONDS"],
          let secs = Int(raw), secs >= 0
    else { return 300_000 }
    return secs * 1000
}
