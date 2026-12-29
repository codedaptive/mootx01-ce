// CorpusContentEngine+DrainLeaseTimers.swift
//
// The drain lease timer test seams: lease-reclaim tests shorten the standby
// pause (`setDrainStandbyPause`) and the lease refresh interval
// (`setLeaseRefreshInterval`); production keeps the defaults. The stored
// timers stay in the actor in CorpusContentEngine.swift. Twin of Rust
// content_engine_queue/drain_timers.rs.

import Foundation

extension CorpusContentEngine {
    /// Override the standby pause for lease-reclaim tests; production keeps the default.
    package func setDrainStandbyPause(_ pause: Duration) {
        drainStandbyPause = pause
    }

    /// Override the lease refresh interval for lease-reclaim tests; production keeps the default.
    package func setLeaseRefreshInterval(_ interval: TimeInterval) {
        leaseRefreshInterval = interval
    }
}
