import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import NeuronKit

@Suite("TopologySnapshotGrowth")
struct TopologySnapshotGrowthTests {
    @Test("tunnel payload carries every vocabulary spelling and flag for live and dead rows")
    func tunnelPayloadVocabulary() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            let cases: [(TunnelKind, String, Int64, String, Int64, String, Int64, String)] = [
                (.supersedes, "supersedes", 0, "active", 0, "weak", 0, "normal"),
                (.references, "references", 1, "proposed", 2, "normal", 16, "elevated"),
                (.blocks, "blocks", 2, "superseded", 4, "strong", 32, "restricted"),
                (.validates, "validates", 3, "withdrawn", 6, "loadBearing", 48, "secret"),
                (.contradicts, "contradicts", 4, "withdrawn", 0, "weak", 0, "normal"),
                (.derivesFrom, "derivesFrom", 0, "active", 0, "weak", 0, "normal"),
                (.covers, "covers", 0, "active", 0, "weak", 0, "normal"),
                (.elaborates, "elaborates", 0, "active", 0, "weak", 0, "normal"),
                (.respondsTo, "respondsTo", 0, "active", 0, "weak", 0, "normal"),
                (.parent, "parent", 0, "active", 0, "weak", 0, "normal")
            ]
            let flags: [Int64] = [0, 1 << 13, 1 << 14, 1 << 15, 0, 0, 0, 0, 0, 0]
            await fake.addDrawer(growthDrawer("target"))
            for (index, item) in cases.enumerated() {
                let id = "source-\(index)"
                await fake.addDrawer(growthDrawer(id))
                await fake.addTunnel(growthTunnel(id, target: "target", kind: item.0,
                    operational: (item.2 << 3) | (item.4 << 9) | flags[index],
                    sensitivity: item.6, dead: index == 3))
            }
            let payload = try await snapshot(fake)
            let edges = try #require(payload["edges"] as? [[String: Any]])
            let tunnels = edges.filter { $0["edgeType"] as? String == "tunnel" }
            #expect(tunnels.count == 10)
            for (index, item) in cases.enumerated() {
                let edge = try #require(tunnels.first { $0["source"] as? String == "source-\(index)" })
                #expect(edge["kind"] as? String == item.1)
                #expect(edge["lifecycle"] as? String == item.3)
                #expect(edge["strength"] as? String == item.5)
                #expect(edge["sensitivity"] as? String == item.7)
                if index >= 4 {
                    #expect(edge["retired"] as? Bool == false)
                    #expect(edge["endorsed"] as? Bool == false)
                    #expect(edge["contested"] as? Bool == false)
                }
            }
            let none = try #require(tunnels.first { $0["source"] as? String == "source-0" })
            #expect(none["retired"] as? Bool == false)
            #expect(none["endorsed"] as? Bool == false)
            #expect(none["contested"] as? Bool == false)

            let retired = try #require(tunnels.first { $0["source"] as? String == "source-1" })
            #expect(retired["retired"] as? Bool == true)
            #expect(retired["endorsed"] as? Bool == false)
            #expect(retired["contested"] as? Bool == false)

            let endorsed = try #require(tunnels.first { $0["source"] as? String == "source-2" })
            #expect(endorsed["retired"] as? Bool == false)
            #expect(endorsed["endorsed"] as? Bool == true)
            #expect(endorsed["contested"] as? Bool == false)

            let contested = try #require(tunnels.first { $0["source"] as? String == "source-3" })
            #expect(contested["retired"] as? Bool == false)
            #expect(contested["endorsed"] as? Bool == false)
            #expect(contested["contested"] as? Bool == true)
        }
    }

    @Test("drawer and tunnel sensitivity round up including off-tier values")
    func sensitivityReadUp() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            let cases: [(Int64, String)] = [(0, "normal"), (16, "elevated"), (20, "restricted"),
                                            (32, "restricted"), (48, "secret"), (50, "secret")]
            await fake.addDrawer(growthDrawer("target"))
            for (index, item) in cases.enumerated() {
                for dead in [false, true] {
                    let id = "d-\(index)-\(dead)"
                    await fake.addDrawer(growthDrawer(id, sensitivity: item.0, dead: dead))
                    await fake.addTunnel(growthTunnel(id, target: "target", sensitivity: item.0, dead: dead))
                }
            }
            let payload = try await snapshot(fake)
            let nodes = try #require(payload["nodes"] as? [[String: Any]])
            let edges = try #require(payload["edges"] as? [[String: Any]])
            for (index, item) in cases.enumerated() {
                for dead in [false, true] {
                    let id = "d-\(index)-\(dead)"
                    let node = try #require(nodes.first { $0["id"] as? String == id })
                    let edge = try #require(edges.first { $0["source"] as? String == id && $0["edgeType"] as? String == "tunnel" })
                    #expect(node["sensitivity"] as? String == item.1)
                    #expect(edge["sensitivity"] as? String == item.1)
                }
            }
        }
    }

    @Test("derived kgFact and nmf bonds omit all tunnel-only keys")
    func derivedEdgesOmitTunnelFields() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            await fake.addDrawer(growthDrawer("a", code: "615"))
            await fake.addDrawer(growthDrawer("b", code: "615"))
            for id in ["a", "b"] {
                await fake.addKGFact(KGFact(id: id, subject: "shared", predicate: "is", object: "object",
                                            sourceDrawerID: id, filedAt: growthNow))
            }
            let payload = try await snapshot(fake)
            let edges = try #require(payload["edges"] as? [[String: Any]])
            for type in ["kgFact", "nmf_bond"] {
                let edge = try #require(edges.first { $0["edgeType"] as? String == type })
                for key in tunnelKeys { #expect(edge[key] == nil) }
            }
        }
    }

    @Test("same-pair tunnel rows remain distinct")
    func parallelTunnelKinds() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            await fake.addDrawer(growthDrawer("a"))
            await fake.addDrawer(growthDrawer("b"))
            await fake.addTunnel(growthTunnel(kind: .references))
            await fake.addTunnel(growthTunnel(id: "second", kind: .blocks))
            let payload = try await snapshot(fake)
            let edges = try #require(payload["edges"] as? [[String: Any]])
            let tunnels = edges.filter { $0["edgeType"] as? String == "tunnel" }
            #expect(tunnels.count == 2)
            #expect(Set(tunnels.compactMap { $0["kind"] as? String }) == Set(["references", "blocks"]))
        }
    }

    @Test("each tunnel attribute independently changes the token", arguments: ["kind", "lifecycle", "strength", "contested", "retired", "endorsed", "sensitivity"])
    func tunnelTokenField(field: String) {
        let base = growthTunnel()
        let changed: Tunnel
        switch field {
        case "kind": changed = growthTunnel(kind: .blocks)
        case "lifecycle": changed = growthTunnel(operational: 1 << 3)
        case "strength": changed = growthTunnel(operational: 2 << 9)
        case "contested": changed = growthTunnel(operational: 1 << 15)
        case "retired": changed = growthTunnel(operational: 1 << 13)
        case "endorsed": changed = growthTunnel(operational: 1 << 14)
        default: changed = growthTunnel(sensitivity: 16)
        }
        let before = TopologyInputsToken(drawers: [], tunnels: [base], facts: [], tree: emptyTree).fingerprint
        let after = TopologyInputsToken(drawers: [], tunnels: [changed], facts: [], tree: emptyTree).fingerprint
        #expect(before != after)
    }

    @Test("drawer sensitivity alone changes the token")
    func drawerSensitivityToken() {
        let before = TopologyInputsToken(drawers: [growthDrawer("a")], tunnels: [], facts: [], tree: emptyTree).fingerprint
        let after = TopologyInputsToken(drawers: [growthDrawer("a", sensitivity: 16)], tunnels: [], facts: [], tree: emptyTree).fingerprint
        #expect(before != after)
    }

    @Test("graph topology passes explicit tunnel and drawer attributes and omits defaults")
    func descriptorPassthrough() async throws {
        try await withSharedIntellectusLock {
            let drawers = [
                TopologyDrawerInput(id: "a", udcCode: "", filedAt: growthNow, eventTime: growthNow,
                                    tombstoned: false, tombstonedAt: nil, sensitivity: "restricted"),
                TopologyDrawerInput(id: "b", udcCode: "", filedAt: growthNow, eventTime: growthNow,
                                    tombstoned: false, tombstonedAt: nil)
            ]
            let tunnels = [
                TopologyTunnelInput(sourceDrawerId: "a", targetDrawerId: "b", filedAt: growthNow,
                                    tombstonedAt: nil, kind: "blocks", lifecycle: "proposed", strength: "strong",
                                    contested: true, retired: true, endorsed: true, sensitivity: "secret"),
                TopologyTunnelInput(sourceDrawerId: "b", targetDrawerId: "a", filedAt: growthNow, tombstonedAt: nil)
            ]
            let graph = NeuronKit.graphTopology(drawers: drawers, tunnels: tunnels, facts: [], estate: "test", now: growthNow)
            let node = try #require(graph.nodes.first { $0.id == "a" })
            let defaultNode = try #require(graph.nodes.first { $0.id == "b" })
            #expect(node.sensitivity == "restricted")
            #expect(defaultNode.sensitivity == nil)
            let edge = try #require(graph.edges.first { $0.source == "a" && $0.edgeType == "tunnel" })
            #expect(edge.kind == "blocks")
            #expect(edge.lifecycle == "proposed")
            #expect(edge.strength == "strong")
            #expect(edge.contested == true)
            #expect(edge.retired == true)
            #expect(edge.endorsed == true)
            #expect(edge.sensitivity == "secret")
            let defaultEdge = try #require(graph.edges.first { $0.source == "b" && $0.edgeType == "tunnel" })
            #expect(defaultEdge.kind == nil)
            #expect(defaultEdge.lifecycle == nil)
            #expect(defaultEdge.strength == nil)
            #expect(defaultEdge.contested == nil)
            #expect(defaultEdge.retired == nil)
            #expect(defaultEdge.endorsed == nil)
            #expect(defaultEdge.sensitivity == nil)
        }
    }

    @Test("a watermark stored without the shape prefix forces one load; the unmatched snapshot fingerprint forces the recompute, and the watermark is rewritten prefixed")
    func bareWatermarkRecomputesOnce() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            await fake.addDrawer(growthDrawer("a"))
            await fake.addDrawer(growthDrawer("b"))
            await fake.addTunnel(growthTunnel())
            let signature = await fake.topologyChangeSignature()
            try await fake.substrate.setMeta(NeuronKitManifestKey.topologyCount, signature)
            let calls = GrowthCallCount()
            _ = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: growthNow, previousFingerprint: "snapshot-before-growth"
            ) { _, _, _, _ in await calls.bump() }
            #expect(await calls.count == 1)
            #expect(await fake.meta(key: NeuronKitManifestKey.topologyCount) == "s3|" + signature)
        }
    }

    @Test("a stale watermark stores the pre-load signature when the inputs fingerprint is unchanged", arguments: [false, true])
    func staleWatermarkRefreshesWithoutRecompute(writeAfterLoad: Bool) async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            await fake.addDrawer(growthDrawer("a"))
            await fake.addDrawer(growthDrawer("b"))
            await fake.addTunnel(growthTunnel())
            let fingerprint = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: growthNow, previousFingerprint: nil
            ) { _, _, _, _ in }.fingerprint
            try await fake.substrate.setMeta(NeuronKitManifestKey.topologyCount, "s3|1,2,3,4,5,6,7,8,9")
            let preWrite = await fake.topologyChangeSignature()
            let calls = GrowthCallCount()
            let beforeLoad = await fake.drawerLoadCount
            _ = try await AutonomicGovernor.topologySnapshotDutyImpl(
                substrate: fake.substrate, now: growthNow, previousFingerprint: fingerprint,
                afterInputsLoaded: {
                    if writeAfterLoad { await fake.addDrawer(growthDrawer("c")) }
                },
                handler: { _, _, _, _ in await calls.bump() })
            #expect(await fake.drawerLoadCount == beforeLoad + 1)
            #expect(await calls.count == 0)
            #expect(await fake.meta(key: NeuronKitManifestKey.topologyCount) == "s3|" + preWrite)
            if writeAfterLoad {
                let currentSignature = await fake.topologyChangeSignature()
                #expect(await fake.meta(key: NeuronKitManifestKey.topologyCount) != "s3|" + currentSignature)
            }
            let afterLoad = await fake.drawerLoadCount
            _ = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: growthNow, previousFingerprint: fingerprint
            ) { _, _, _, _ in await calls.bump() }
            #expect(await fake.drawerLoadCount == afterLoad + (writeAfterLoad ? 1 : 0))
            #expect(await calls.count == (writeAfterLoad ? 1 : 0))
        }
    }

    @Test("a watermark stored with the shape prefix skips the load")
    func prefixedWatermarkSkips() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            await fake.addDrawer(growthDrawer("a"))
            await fake.addDrawer(growthDrawer("b"))
            await fake.addTunnel(growthTunnel())
            let signature = await fake.topologyChangeSignature()
            try await fake.substrate.setMeta(NeuronKitManifestKey.topologyCount, "s3|" + signature)
            let calls = GrowthCallCount()
            _ = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: growthNow, previousFingerprint: "snapshot-before-growth"
            ) { _, _, _, _ in await calls.bump() }
            #expect(await calls.count == 0)
        }
    }
}
