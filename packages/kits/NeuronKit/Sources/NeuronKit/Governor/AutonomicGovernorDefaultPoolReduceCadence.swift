// AutonomicGovernorDefaultPoolReduceCadence.swift
//
// The default pool-reduce cadence of `AutonomicGovernor.init` (AutonomicGovernor.swift).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

/// Read the pool-reduce cadence from the environment.
///
/// `MOOTX01_POOL_REDUCE_CADENCE_SECONDS` controls the MINIMUM spacing between
/// novel-token reduce passes. Default 0 — NEAR-REALTIME: the reducer is
/// considered every governor tick. Each pass seeds a missing artifact, reconciles
/// its version and loads it before scanning submissions. An absent/empty pool
/// returns `isNoop` even after a reseed, so the governor does not swap. When the pool
/// crosses the submission threshold a file lands in the pool directory, and the
/// very next tick folds it into the writable WordClassTable artifact and live-
/// swaps the running tagger. The reduce latency floor is therefore the base
/// tick (`MOOTX01_BRAIN_TICK_MS`), not a fixed hour.
///
/// A positive value sets a minimum spacing (test determinism / load
/// throttling); 0 is the shipping near-realtime default. Invalid or absent
/// values fall back to 0. A free function (not a method) so it can be a default
/// argument of `AutonomicGovernor.init` without the Swift `self`/`Self`
/// restriction in default-argument expressions.
public func autonomicGovernorDefaultPoolReduceCadenceMs() -> Int {
    guard let raw = ProcessInfo.processInfo.environment["MOOTX01_POOL_REDUCE_CADENCE_SECONDS"],
          let secs = Int(raw), secs >= 0
    else { return 0 }
    return secs * 1000
}
