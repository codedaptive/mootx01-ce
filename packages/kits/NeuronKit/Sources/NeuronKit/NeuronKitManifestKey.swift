// NeuronKitManifestKey.swift
//
// Namespaced estate-manifest keys for NeuronKit daemon and governor state, read by the stores in EstateManifestPolicyStore.swift.

import Foundation
import GeniusLocusKit

/// Namespaced manifest keys for NeuronKit daemon state. Namespaced
/// to avoid collision with the typed v1 `ManifestKey` set.
enum NeuronKitManifestKey {
    static let dreamingPolicy = "neuronkit.dreaming.policy"
    static let dreamingBandit = "neuronkit.dreaming.bandit"
    static let dreamingState = "neuronkit.dreaming.state"
    static let maintenancePolicy = "neuronkit.maintenance.policy"
    static let maintenanceState = "neuronkit.maintenance.state"

    // Governor compute-cache keys avoid retaining full-estate state in memory.
    // Each duty persists its computed output + a change-detection watermark
    // so that the next cadence invocation can skip an expensive full-estate
    // load when the estate is unchanged.
    //
    // Key format: "governor.<duty>.scores.v1" (JSON blob of [String: Float])
    //             "governor.<duty>.count.v1"  (watermark string, format varies
    //                                          by duty — see below)
    //
    // Watermark formats by duty:
    //   centralityCount, topologyCount:
    //     Composite topology-change signature produced by
    //     `GeniusLocusKit.topologyChangeSignature(for:)`:
    //     eleven comma-separated counts (audit events, tunnels, KG facts,
    //     tunnels retired, endorsed, contested, proposed, superseded and
    //     withdrawn, then node rows and tombstoned node rows) that detect
    //     drawer, tunnel, KG-fact, tunnel review and node writes; paired
    //     opposite edits (on two tunnels, or a node tombstoned while a
    //     tombstoned chest is revived) can leave every count equal.
    //     NeuronKit compares it as an opaque string.
    //     centralityCount stores it bare; topologyCount stores it as
    //     "s3|" + the signature (`AutonomicGovernor.topologyWatermarkShape`),
    //     so a watermark of another shape misses once.
    //     Tunnel and KG-fact writes produce no audit event, so an audit-only
    //     watermark would miss them, leaving centrality and topology stale.
    //     A bare-Int value fails the format check and is treated as changed.
    //
    //   preferenceCount:
    //     Bare audit-event count as a decimal Int string, read via
    //     `hasAuditGrown(for:since:)`. Preferences model recall-trace reward
    //     history, which is driven by drawer captures (audited). Tunnels and
    //     KG-facts do not affect recall traces, so the audit-only watermark
    //     is correct and sufficient for the preference duty.
    static let centralityScores = "governor.centrality.scores.v1"
    static let centralityCount  = "governor.centrality.count.v1"
    static let preferenceScores = "governor.preference.scores.v1"
    static let preferenceCount  = "governor.preference.count.v1"
    static let topologyCount    = "governor.topology.count.v1"
}
