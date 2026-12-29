// FakeGovernorGraphSubstrate.swift
//
// Graph-duty inputs and metadata without an estate. Drawer inserts advance the
// audit component; tunnel and fact inserts advance only their own row counts,
// matching the GLK signature contract exercised by the end-to-end probes.
// The estate node tree is always empty.

import Foundation
import GeniusLocusKit
import LocusKit
@testable import NeuronKit

private let graphFixtureNow = Date(timeIntervalSince1970: 1_750_000_000)

actor FakeGovernorGraphSubstrate {
    nonisolated let estateUUID: UUID
    private var drawers: [Drawer] = []
    private var tunnels: [Tunnel] = []
    private var facts: [KGFact] = []
    private let tree = EstateNodeTree(rootId: "", nodes: [])
    private var metadata: [String: String] = [:]
    private(set) var graphCache: GraphCentralityCache?
    private(set) var drawerLoadCount = 0
    private(set) var tunnelLoadCount = 0
    private(set) var factLoadCount = 0
    private(set) var treeLoadCount = 0
    private(set) var metadataWriteCount = 0
    private var signatureError: (any Error)?

    init(estateUUID: UUID = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1))) {
        self.estateUUID = estateUUID
    }

    nonisolated var substrate: GovernorGraphSubstrate {
        GovernorGraphSubstrate(
            estateUUID: estateUUID,
            meta: { key in await self.meta(key: key) },
            topologyChangeSignature: { try await self.readSignature() },
            registerGraphCache: { cache in await self.registerGraphCache(cache) },
            allDrawers: { await self.loadDrawers() },
            allTunnels: { await self.loadTunnels() },
            recallKGFacts: { await self.loadFacts() },
            estateNodeTree: { await self.loadTree() },
            auditTrail: { _ in [] },
            setMeta: { key, value in await self.setMeta(key: key, value: value) })
    }

    @discardableResult
    func addDrawer(id: String) -> Drawer {
        let drawer = Drawer(
            id: id, content: "graph-duty-\(id)", parentNodeId: "graph-duty-room",
            addedBy: "test", filedAt: graphFixtureNow, embeddingModelID: "none",
            lineageID: estateUUID, udcCode: "000")
        drawers.append(drawer)
        return drawer
    }

    func addDrawer(_ drawer: Drawer) {
        drawers.append(drawer)
    }

    func addTunnel(_ tunnel: Tunnel) {
        tunnels.append(tunnel)
    }

    func addKGFact(_ fact: KGFact) {
        facts.append(fact)
    }

    func addTunnel(from sourceID: String, to targetID: String) {
        tunnels.append(Tunnel(
            id: "tunnel-\(tunnels.count)",
            sourceWing: "graph-duty-wing", sourceRoom: "graph-duty-room",
            sourceDrawerId: sourceID,
            targetWing: "graph-duty-wing", targetRoom: "graph-duty-room",
            targetDrawerId: targetID, label: "graph-duty-edge", kind: .references,
            addedBy: "test", filedAt: graphFixtureNow))
    }

    func addKGFact(subject: String = "SigTestSubject") {
        facts.append(KGFact(
            id: "fact-\(facts.count)", subject: subject, predicate: "is",
            object: "SigTestObject", sourceDrawerID: "", filedAt: graphFixtureNow))
    }

    func topologyChangeSignature() -> String {
        "\(drawers.count),\(tunnels.count),\(facts.count)"
    }

    func failSignatureReads(with error: any Error) {
        signatureError = error
    }

    private func readSignature() throws -> String {
        if let signatureError { throw signatureError }
        return topologyChangeSignature()
    }

    func meta(key: String) -> String? { metadata[key] }

    private func setMeta(key: String, value: String) {
        metadata[key] = value
        metadataWriteCount += 1
    }

    private func loadDrawers() -> [Drawer] {
        drawerLoadCount += 1
        return drawers
    }

    private func loadTunnels() -> [Tunnel] {
        tunnelLoadCount += 1
        return tunnels
    }

    private func loadFacts() -> [KGFact] {
        factLoadCount += 1
        return facts
    }

    private func loadTree() -> EstateNodeTree {
        treeLoadCount += 1
        return tree
    }

    private func registerGraphCache(_ cache: GraphCentralityCache) {
        graphCache = cache
    }
}
