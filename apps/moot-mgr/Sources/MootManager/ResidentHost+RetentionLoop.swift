// ResidentHost+RetentionLoop.swift
//
// The retention loop.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

extension ResidentHost {
    // MARK: - Retention loop

    /// Launch the retention loop: wake every `retentionCadence` seconds and run
    /// one pass. The loop owns the clock boundary (determinism applies to the
    /// store engines, which receive the computed cutoff — not to the host's own
    /// timer). Cancelled by `stop()`.
    func startRetentionLoop() {
        let cadence = config.manager.retentionCadence
        let clock = self.clock
        let manager = self.manager
        retentionTask = Task {
            while !Task.isCancelled {
                try? await Task.sleep(nanoseconds: UInt64(cadence * 1_000_000_000))
                if Task.isCancelled { break }
                _ = try? await manager.runRetention(now: clock())
            }
        }
    }
}
