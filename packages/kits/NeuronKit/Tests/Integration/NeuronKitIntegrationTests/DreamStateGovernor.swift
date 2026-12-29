import Foundation
import GeniusLocusKit
@testable import NeuronKit

/// Counts the dreaming-state manifest boundary, forwarding every write to GLK.
actor DreamStateManifestWrites {
    private(set) var count = 0
    func record(_ key: String) {
        if key == "neuronkit.dreaming.state" { count += 1 }
    }
}

func dreamStateGovernor(_ estate: DreamStateEstate, writes: DreamStateManifestWrites) -> AutonomicGovernor {
    let kit = estate.kit
    let handle = estate.handle
    let real = GovernorDaemonSeams.estate(kit: kit, handle: handle)
    let store = EstateManifestDreamingPolicyStore(
        meta: { key in try await kit.meta(in: handle, key: key) },
        setMeta: { key, value in
            await writes.record(key)
            try await kit.setMeta(in: handle, key: key, value: value)
        })
    let seams = GovernorDaemonSeams(
        dreamingReader: real.dreamingReader, dreamingSink: real.dreamingSink,
        rewardSource: real.rewardSource, dreamingPolicyStore: store,
        growthProbe: real.growthProbe, thetaRetrainHook: real.thetaRetrainHook,
        maintenanceReader: real.maintenanceReader, maintenanceSink: real.maintenanceSink,
        maintenancePolicyStore: real.maintenancePolicyStore, performanceHealthDuty: real.performanceHealthDuty)
    return AutonomicGovernor(
        substrate: .estate(kit: kit, handle: handle, graphAnalyticsHandler: nil,
                           topologyHandler: nil, topologySnapshotLoader: nil),
        daemonSeams: seams, hnswMaintenance: nil, baseTickMs: 5000,
        graphAnalyticsIntervalMs: 600_000, graphCentralityIntervalMs: 600_000,
        preferenceIntervalMs: 600_000, topologyCadenceMs: 600_000,
        poolReduceCadenceMs: 600_000, topologyFingerprintLoader: nil, topologyGate: nil,
        poolDirectory: nil, poolTableArtifactURL: nil, gcSweepIntervalMs: 30_000,
        clock: { dreamStateNow }, sessionIDSource: { "dream-state-rit" })
}
