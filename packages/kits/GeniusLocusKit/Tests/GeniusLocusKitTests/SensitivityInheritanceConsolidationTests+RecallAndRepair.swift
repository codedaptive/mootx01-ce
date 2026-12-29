// SensitivityInheritanceConsolidationTests+RecallAndRepair.swift
// SensitivityInheritanceConsolidationTests: the vagueRecall hop-1 ceiling, the repair prologue and off-tier read-up (suite declared in SensitivityInheritanceConsolidationTests.swift).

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
    // MARK: - VagueRecall hop-1 ceiling (§D.3)

    @Test("secret vague item is invisible to vagueRecall hop-1 (§D.3 ≤ elevated ceiling)")
    func vagueWithheldCountExcludesPrimarySecretCandidate() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()

        // Four secret items that cluster together.
        for body in clusterBodies {
            _ = try await captureItem(body: body, sensitivity: .secret, kit: kit, handle: handle)
        }

        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        let produced = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged)
        #expect(produced == 1, "cluster must produce one vague item")

        // Verify the vague item is secret.
        let estate = try await kit.estate(for: handle)
        let allDrawers = try await estate.drawersIn(wing: "Agentic Memory", room: "inbox")
        let vd = try #require(allDrawers.first { $0.isVague }, "vague drawer must exist")
        #expect(vd.adjectiveSensitivity == .secret,
                "secret cluster must produce a .secret vague drawer")

        // vagueRecall must NOT return the secret vague item in hop-1 (§D.3 ceiling).
        let result = try await kit.vagueRecall(
            handle, query: "Project Falcon rollout checklist", now: now)
        let hasSecretHit = result.vagueHits.contains { $0.adjectiveSensitivity == .secret }
        #expect(!hasSecretHit,
                "vagueRecall hop-1 must not surface .secret vague items (≤ .elevated ceiling)")
        // Also: hop-2 constituents must not include secret items surfaced via hop-1 leakage.
        let hasSecretConstituentViaHop1 = result.constituents.contains {
            $0.adjectiveSensitivity == .secret
        }
        #expect(!hasSecretConstituentViaHop1,
                "hop-2 must not surface .secret constituents via a .secret vague item (hop-1 gates)")
        #expect(result.withheldBySensitivity == 1,
                "only the secret hop-1 vague candidate counts; constituents do not")
    }

    @Test("elevated vague item IS visible to vagueRecall hop-1")
    func elevatedVagueVisibleToVagueRecall() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()

        for body in clusterBodies {
            _ = try await captureItem(body: body, sensitivity: .elevated, kit: kit, handle: handle)
        }

        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        _ = try await kit.consolidationSweep(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged)

        let result = try await kit.vagueRecall(
            handle, query: "Project Falcon rollout checklist", now: now)
        // Elevated is ≤ .elevated, so it must appear.
        let hasElevatedHit = result.vagueHits.contains { $0.adjectiveSensitivity == .elevated }
        #expect(hasElevatedHit,
                "vagueRecall hop-1 must surface .elevated vague items (≤ .elevated ceiling allows it)")
    }

    // MARK: - Repair prologue (§D.6 #4)

    /// Under-tiered vague drawer is promoted by the repair prologue on the
    /// next sweep; a second sweep is idempotent (repairedItems == 0).
    ///
    /// Scenario: after normal consolidation produces a .restricted vague row,
    /// the test zeroes the row's adjective bitmap (simulating consolidation
    /// that ran before sensitivity inheritance shipped). The next
    /// consolidationSweepReport call must detect the under-tiered row and
    /// promote it — repairedItems == 1, drawer at .restricted, lineage
    /// tunnels at .restricted. A second sweep must be a no-op: repairedItems
    /// == 0.
    @Test("repair prologue: under-tiered vague drawer is promoted on next sweep (§D.6 #4)")
    func repairPrologue_underTieredVagueIsRestamped() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date()
        let aged = now.addingTimeInterval(91 * 86_400)

        // Step 1: produce a correctly-stamped restricted vague item.
        for body in clusterBodies.prefix(3) {
            _ = try await captureItem(body: body, sensitivity: .normal, kit: kit, handle: handle)
        }
        _ = try await captureItem(body: clusterBodies[3], sensitivity: .restricted,
                                  kit: kit, handle: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let produced = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: aged)
        #expect(produced == 1, "setup: cluster must consolidate to one vague item")

        // Step 2: locate the vague drawer and zero its adjective bitmap,
        // simulating a row that was consolidated before sensitivity inheritance
        // shipped. repairVagueAdjectiveBitmap with newAdjective=0 drops the
        // sensitivity field (bits 6–11) to Normal while constituents remain
        // Restricted.
        let estate = try await kit.estate(for: handle)
        let allBefore = try await estate.allDrawers()
        let vd = try #require(allBefore.first { $0.isVague },
                              "vague drawer must exist after setup consolidation")

        try await estate.repairVagueAdjectiveBitmap(
            drawerId: vd.id, newAdjective: 0, now: aged)

        // Confirm the corruption: the row must appear under-tiered.
        let corrupted = try await estate.allDrawers()
        let vdCorrupted = try #require(corrupted.first { $0.id == vd.id })
        #expect(vdCorrupted.adjectiveSensitivity == .normal,
                "zeroed adjective bitmap must make vague drawer appear .normal (under-tiered)")

        // Step 3: sweep 1 — repair prologue must detect and promote.
        let report1 = try await kit.consolidationSweepReport(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(86_400))
        #expect(report1.repairedItems == 1,
                "sweep 1: repair prologue must report exactly one repaired vague drawer")

        // The vague drawer must carry .restricted after repair.
        let afterRepair = try await estate.allDrawers()
        let vdRepaired = try #require(afterRepair.first { $0.id == vd.id })
        #expect(vdRepaired.adjectiveSensitivity == .restricted,
                "after repair: vague drawer must carry .restricted (max over constituents)")

        // All _consolidated_from tunnels for this vague item must also carry
        // .restricted. The repair prologue restamps tunnels even when only the
        // vague drawer's bitmap was zeroed.
        let allTunnels = try await estate.allTunnels()
        let cfTunnels = allTunnels.filter {
            $0.label == "_consolidated_from" && $0.sourceDrawerId == vd.id
        }
        #expect(!cfTunnels.isEmpty,
                "_consolidated_from tunnels must exist for the repaired vague item")
        #expect(cfTunnels.allSatisfy { $0.adjectiveSensitivity == .restricted },
                "all _consolidated_from tunnels must carry .restricted after repair")

        // Step 4: sweep 2 — idempotent; estate is now correctly stamped.
        let report2 = try await kit.consolidationSweepReport(
            handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn,
            now: aged.addingTimeInterval(2 * 86_400))
        #expect(report2.repairedItems == 0,
                "sweep 2: repair prologue must be idempotent on a correctly-stamped estate")
    }

    // MARK: - Off-tier levels read up (LOCUSKIT_SPEC § B-8c)

    /// Consolidation reads every adjective level up (Bob 2026-10-13,
    /// R-TGT-CEIL): a constituent stored at the off-tier raw 40 counts as
    /// .secret, never as .normal. After a normal cluster consolidates, one
    /// constituent's stored raw becomes 40; the repair prologue on the next
    /// sweep promotes the vague drawer to .secret (raw 48). The downward
    /// decode read 40 as .normal and left the vague drawer at .normal. Rust
    /// twin: `consolidation_reads_an_off_tier_constituent_as_secret`.
    @Test("consolidation treats an off-tier constituent level as the most sensitive")
    func offTierConstituentReadsUpInConsolidation() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "sensitivity-consolidation-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "Off-tier Consolidation Test Estate", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: owner, params: params,
                                             embeddingModels: [.deterministic], now: fixedReferenceTime)
        let now = Date()
        let aged = now.addingTimeInterval(91 * 86_400)
        for body in clusterBodies {
            _ = try await captureItem(body: body, sensitivity: .normal, kit: kit, handle: handle)
        }
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let produced = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: aged)
        #expect(produced == 1, "setup: cluster must consolidate to one vague item")
        let estate = try await kit.estate(for: handle)
        let vd = try #require(try await estate.allDrawers().first { $0.isVague })
        #expect(vd.adjectiveSensitivity == .normal, "setup: an all-normal vague drawer")

        // A foreign or corrupt write leaves one constituent at off-tier raw 40.
        let constituentID = try #require(try await estate.vagueConstituents(of: vd.id).first)
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(40 << 6)],
            where: .eq(Column(table: "drawers", name: "id"), .text(constituentID)))

        let report = try await kit.consolidationSweepReport(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: aged.addingTimeInterval(86_400))
        #expect(report.repairedItems == 1, "the repair prologue promotes the vague drawer")
        let repaired = try #require(try await estate.allDrawers().first { $0.id == vd.id })
        #expect(repaired.adjectiveBitmap >> 6 & 63 == Int64(AdjectiveSensitivity.secret.rawValue),
                "the vague drawer carries .secret, the read-up tier of raw 40")
    }
}
