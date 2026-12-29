// TopologyInputsToken.swift
//
// The change-detection token over the inputs of the topology snapshot duty (AutonomicGovernor+TopologySnapshot.swift).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import SubstrateTypes

/// A cheap, order-independent CHANGE-DETECTION token over the topology duty's
/// INPUTS, used to skip recomputation when the estate is unchanged between
/// cadences. Its `fingerprint` is a STABLE, process-independent string: it is
/// persisted beside the topology snapshot and loaded on the next process start,
/// so an unchanged estate skips the expensive `graphTopology` recompute even
/// across a restart. The digest is FNV-1a over canonical bytes — NOT Swift
/// `hashValue`, which is salted per launch and would not compare across processes.
///
/// Built from already-fetched rows only — counts, maximum ingest/event instants,
/// dead counts, and a sorted digest of every drawer, tunnel, active fact and
/// estate tree node field the snapshot carries: each drawer's sensitivity,
/// parent node, trust, state and confidence, each tunnel's kind, lifecycle,
/// strength, contested, retired, endorsed and sensitivity, and each tree node's
/// parent, kind, live count, hidden flag and name.
public struct TopologyInputsToken: Sendable, Equatable {
    public let drawerCount: Int
    public let tunnelCount: Int
    public let factCount: Int
    public let deadDrawerCount: Int
    public let deadTunnelCount: Int
    public let maxFiledAt: Date?
    public let maxEventTime: Date?
    /// Stable FNV-1a over the sorted, length-prefixed input records above, so
    /// same-count structural or attribute changes cannot be missed.
    public let inputsDigest: UInt64

    // Package-internal initialiser — tests in the same module use this; cross-module
    // consumers receive tokens from the governor itself, never construct them directly.
    init(drawers: [Drawer], tunnels: [Tunnel], facts: [KGFact], tree: EstateNodeTree) {
        self.drawerCount = drawers.count
        self.tunnelCount = tunnels.count
        self.factCount = facts.count
        self.deadDrawerCount = drawers.lazy.filter(\.isTopologyDead).count
        self.deadTunnelCount = tunnels.lazy.filter { $0.tombstonedAt != nil }.count
        let drawerMaxFiled = drawers.lazy.map(\.filedAt).max()
        let tunnelMaxFiled = tunnels.lazy.map(\.filedAt).max()
        self.maxFiledAt = [drawerMaxFiled, tunnelMaxFiled].compactMap { $0 }.max()
        self.maxEventTime = drawers.lazy.map(\.eventTime).max()
        func field(_ value: String) -> String { "\(value.utf8.count):\(value)" }
        var records: [String] = []
        records.reserveCapacity(drawers.count + tunnels.count + facts.count + tree.nodes.count)
        for d in drawers {
            records.append([
                "drawer", d.id, d.udcCode,
                String(d.filedAt.timeIntervalSince1970),
                String(d.eventTime.timeIntervalSince1970),
                d.isTopologyDead ? "1" : "0",
                d.tombstonedAt.map { String($0.timeIntervalSince1970) } ?? "-",
                TopologyWireSpelling.sensitivity(d.adjectiveSensitivityReadUp),
                d.parentNodeId, TopologyWireSpelling.trust(d.trust),
                TopologyWireSpelling.state(d.state), TopologyWireSpelling.confidence(d.confidence),
            ].map(field).joined())
        }
        for tunnel in tunnels {
            records.append([
                "tunnel", tunnel.sourceDrawerId ?? "-", tunnel.targetDrawerId ?? "-",
                String(tunnel.filedAt.timeIntervalSince1970),
                tunnel.tombstonedAt.map { String($0.timeIntervalSince1970) } ?? "-",
                TopologyWireSpelling.kind(tunnel.kind),
                TopologyWireSpelling.lifecycle(tunnel.lifecycle),
                TopologyWireSpelling.strength(tunnel.strength),
                tunnel.isContested ? "1" : "0",
                tunnel.isRetired ? "1" : "0",
                tunnel.isEndorsed ? "1" : "0",
                TopologyWireSpelling.sensitivity(TopologyWireSpelling.readUp(tunnel)),
            ].map(field).joined())
        }
        for fact in facts {
            records.append([
                "fact", fact.id, fact.subject, fact.sourceDrawerID,
                String(fact.filedAt.timeIntervalSince1970),
            ].map(field).joined())
        }
        for node in tree.nodes {
            records.append([
                "node", node.id, node.parentId, node.kind.rawValue, String(node.liveDrawerCount),
                node.isHidden ? "1" : "0", node.displayName ?? "-",
            ].map(field).joined())
        }
        var digest: UInt64 = 0xcbf2_9ce4_8422_2325
        for record in records.sorted() {
            for byte in record.utf8 {
                digest ^= UInt64(byte)
                digest = digest &* 0x0000_0100_0000_01b3
            }
            digest ^= 0xff
            digest = digest &* 0x0000_0100_0000_01b3
        }
        self.inputsDigest = digest
        self.overrideFingerprint = nil
    }

    /// Skip-path token: carries a known fingerprint directly, WITHOUT loading
    /// the estate, when the cheap watermark shows the estate is unchanged. All
    /// count fields read zero and are never consumed on this path.
    init(unchangedFingerprint: String) {
        self.drawerCount = 0
        self.tunnelCount = 0
        self.factCount = 0
        self.deadDrawerCount = 0
        self.deadTunnelCount = 0
        self.maxFiledAt = nil
        self.maxEventTime = nil
        self.inputsDigest = 0
        self.overrideFingerprint = unchangedFingerprint
    }

    /// When set (skip-path init), `fingerprint` returns this verbatim instead
    /// of recomputing from the (empty) input fields.
    private let overrideFingerprint: String?
    /// Names the snapshot's live rule: a fingerprint stored without it misses once and the estate recomputes.
    private static let liveRuleSegment = "lr1"

    /// Stable, persistable fingerprint of these inputs. Two tokens are equal iff
    /// their fingerprints are equal, so the duty's dirty-check compares
    /// fingerprints — and the same comparison holds across process restarts when
    /// one side is loaded from disk. The `cfN` prefix is the coordinate-frame
    /// recalculation floor, then `liveRuleSegment`: `cf<N>:lr1:<drawerCount>:...`.
    /// Bumping either changes the fingerprint even when every estate input is unchanged.
    public var fingerprint: String {
        if let overrideFingerprint { return overrideFingerprint }
        let filed = maxFiledAt.map { String($0.timeIntervalSince1970) } ?? "-"
        let event = maxEventTime.map { String($0.timeIntervalSince1970) } ?? "-"
        return [
            "cf\(TopologyProjector.coordinateFrameVersion)", Self.liveRuleSegment,
            String(drawerCount), String(tunnelCount), String(factCount),
            String(deadDrawerCount), String(deadTunnelCount), filed, event,
            String(inputsDigest),
        ].joined(separator: ":")
    }

    /// Fingerprint equality, not field equality: the skip-path token carries
    /// the prior fingerprint verbatim with zeroed count fields, and it must
    /// compare equal to the full computed token for the same estate state.
    /// The fingerprint embeds every input field, so this loses no distinction
    /// between computed tokens.
    public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.fingerprint == rhs.fingerprint
    }
}
