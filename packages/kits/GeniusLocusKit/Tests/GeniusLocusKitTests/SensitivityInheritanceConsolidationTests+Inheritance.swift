// SensitivityInheritanceConsolidationTests+Inheritance.swift
// SensitivityInheritanceConsolidationTests: max-sensitivity clusters, the fold-in monotone ceiling and privacy-mark inheritance (suite declared in SensitivityInheritanceConsolidationTests.swift).

import Testing
import EngramLib
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import GeniusLocusKit

extension SensitivityInheritanceConsolidationTests {
    // MARK: - Mixed-sensitivity cluster

    @Test("mixed-sensitivity cluster: vague drawer carries max constituent sensitivity")
    func mixedSensitivityCluster_vagueCarriesMax() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()

        // Three normal + one restricted item that cluster together.
        for body in clusterBodies.prefix(3) {
            _ = try await captureItem(body: body, sensitivity: .normal, kit: kit, handle: handle)
        }
        _ = try await captureItem(body: clusterBodies[3], sensitivity: .restricted, kit: kit, handle: handle)

        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        let produced = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged)
        #expect(produced == 1, "cluster must produce exactly one vague item")

        // The vague drawer must carry .restricted (max of normal and restricted).
        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.drawersIn(wing: "Agentic Memory", room: "inbox")
        let vagueDrawer = allDrawers.first { $0.isVague }
        let vd = try #require(vagueDrawer, "vague drawer must exist after consolidation")
        #expect(vd.adjectiveSensitivity == .restricted,
                "vague drawer must carry .restricted (max over constituents)")
    }

    @Test("all-normal cluster: vague drawer stays at .normal")
    func allNormalCluster_vagueStaysNormal() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()

        for body in clusterBodies {
            _ = try await captureItem(body: body, sensitivity: .normal, kit: kit, handle: handle)
        }

        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        let produced = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged)
        #expect(produced == 1)

        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.drawersIn(wing: "Agentic Memory", room: "inbox")
        let vd = try #require(allDrawers.first { $0.isVague }, "vague drawer must exist")
        #expect(vd.adjectiveSensitivity == .normal,
                "all-normal cluster must produce a .normal vague drawer")
    }

    // MARK: - Fold-in monotone ceiling

    @Test("fold-in monotone ceiling: adding normal items to a restricted vague item never lowers tier")
    func foldIn_monotonicCeiling() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()

        // Initial cluster: 3 normal + 1 restricted → vague at restricted.
        for body in clusterBodies.prefix(3) {
            _ = try await captureItem(body: body, sensitivity: .normal, kit: kit, handle: handle)
        }
        _ = try await captureItem(body: clusterBodies[3], sensitivity: .restricted, kit: kit, handle: handle)

        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        _ = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged)

        // A fifth NORMAL item arrives and folds in.
        let fifthBody = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria confirmed the Falcon rollout checklist."
        _ = try await captureItem(body: fifthBody, sensitivity: .normal, kit: kit, handle: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: aged.addingTimeInterval(3_600))

        var foldConfig = ConsolidationConfig()
        foldConfig.hammingCeiling = 90
        let report = try await kit.consolidationSweepReport(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(92 * 86_400),
            config: foldConfig)
        #expect(report.foldIns == 1, "fifth item must fold into existing vague item")

        // The v2 vague drawer must still carry .restricted — fold-in must not lower tier.
        let v2Hits = try await kit.vagueRecall(
            handle, query: "Project Falcon rollout checklist", now: now)
        // vagueRecall hop-1 is capped at ≤ .elevated, so a restricted vague item
        // is invisible — this is expected and correct behaviour after §D.3.
        // Instead verify the v2 tier directly through the estate.
        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.drawersIn(wing: "Agentic Memory", room: "inbox")
        let activeVague = allDrawers.filter { $0.isVague && $0.state != .superseded }
        let v2 = try #require(activeVague.first, "one active vague version must exist")
        #expect(v2.adjectiveSensitivity == .restricted,
                "fold-in into a restricted vague item must not lower the tier below .restricted")
        _ = v2Hits // acknowledge use; hop-1 result not asserted (restricted is expected absent)
    }

    // MARK: - Privacy marks inherit (ruling V3 A)

    @Test("a cluster with a vault-class drawer: the vague drawer carries bit 30 and the stricter access")
    func vaultClassCluster_vagueCarriesBit30() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()
        // Three normal public items and one elevated public vault-class item.
        for body in clusterBodies.prefix(3) {
            _ = try await captureItem(body: body, exportability: .public_, kit: kit, handle: handle)
        }
        _ = try await captureItem(body: clusterBodies[3], sensitivity: .elevated, featureFlags: .isVaultClass,
                                  exportability: .public_, kit: kit, handle: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let produced = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: now.addingTimeInterval(91 * 86_400))
        #expect(produced == 1)
        let estate = try await kit.estate(for: handle)
        let vd = try #require(try await estate.drawersIn(wing: "Agentic Memory", room: "inbox").first { $0.isVague })
        #expect(vd.isVaultClass, "a vague drawer built from a vault-class drawer is vault-class")
        #expect(vd.adjectiveSensitivity == .elevated, "the stricter sensitivity")
        #expect(vd.exportability == .private_, "born private: stricter than every public input")
    }

    /// An unmarked drawer that matches the vault-import rule (channel
    /// importedFile, actor not the JSON or palace importer) is vault-sourced,
    /// so the vague drawer built from it carries bit 30. Rust
    /// twin: `a_cluster_with_an_unmarked_vault_import_drawer_makes_a_vault_class_vague_drawer`.
    @Test("a cluster with an unmarked vault-import drawer: the vague drawer carries bit 30")
    func unmarkedVaultImportCluster_vagueCarriesBit30() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()
        for body in clusterBodies.prefix(3) {
            _ = try await captureItem(body: body, exportability: .public_, kit: kit, handle: handle)
        }
        _ = try await captureItem(body: clusterBodies[3], exportability: .public_, channel: .importedFile,
                                  kit: kit, handle: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let produced = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: now.addingTimeInterval(91 * 86_400))
        #expect(produced == 1)
        let estate = try await kit.estate(for: handle)
        let drawers = try await estate.drawersIn(wing: "Agentic Memory", room: "inbox")
        #expect(drawers.contains { !$0.isVague && $0.matchesVaultImportRule && !$0.isVaultClass }, "the source is unmarked")
        let vd = try #require(drawers.first { $0.isVague })
        #expect(vd.isVaultClass, "a vague drawer built from an unmarked vault-import drawer is vault-class")
    }

    @Test("a fold-in of a vault-class drawer: the v2 vague drawer carries bit 30")
    func foldInOfVaultClass_v2CarriesBit30() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()
        for body in clusterBodies {
            _ = try await captureItem(body: body, kit: kit, handle: handle)
        }
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        _ = try await kit.consolidationSweep(handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: aged)
        let estate = try await kit.estate(for: handle)
        let first = try #require(try await estate.drawersIn(wing: "Agentic Memory", room: "inbox").first { $0.isVague })
        #expect(!first.isVaultClass, "no input was vault-class")

        let fifthBody = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria confirmed the Falcon rollout checklist."
        _ = try await captureItem(body: fifthBody, featureFlags: .isVaultClass, kit: kit, handle: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: aged.addingTimeInterval(3_600))
        var foldConfig = ConsolidationConfig()
        foldConfig.hammingCeiling = 90
        let report = try await kit.consolidationSweepReport(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(92 * 86_400), config: foldConfig)
        #expect(report.foldIns == 1)
        let active = try await estate.drawersIn(wing: "Agentic Memory", room: "inbox")
            .filter { $0.isVague && $0.state != .superseded }
        let v2 = try #require(active.first)
        #expect(v2.isVaultClass, "the fold-in carries the folded vault drawer's mark")
    }
}
