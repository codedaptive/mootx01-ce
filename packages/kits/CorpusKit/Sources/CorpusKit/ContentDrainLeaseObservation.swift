// ContentDrainLeaseObservation.swift
//
// The content drain worker's lease observation (DEBUG test seam).

#if DEBUG
/// Worker events, not inferred lease state: entry and reclaim-call counts stay independent.
internal struct ContentDrainLeaseObservation: Sendable, Equatable {
    var standbyPolls = 0
    var holdingEntries = 0
    var reclaimRuns = 0
    var reclaimedJobs = 0
}
#endif
