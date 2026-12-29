// CommunityTransferTests+ImportPlan.swift
//
// importSource recognition, importPlan classification and its count invariant (CORE-07 transfer).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import Mootx01TestSupport
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory

extension CommunityTransferTests {

    // MARK: - importSource recognizes a valid MOOT JSON seed file

    @Test("D1-T3: importSource returns selected{MOOT JSON} for a valid seed file")
    func importSourceRecognized() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()
        let seedURL = try scratch.writeSeedFile(recordCount: 3)
        let bookmark = Data(seedURL.absoluteString.utf8)
        let result = await coord.importSource(bookmark: bookmark, displayName: "test-seed")
        #expect(assertContentFrame(result))
        #expect(structuredField(result, "outcome") == "selected",
                "Expected selected, got: \(String(describing: structuredField(result, "outcome")))")
        guard case .object(let obj) = result,
              case .object(let sc) = obj["structuredContent"],
              case .object(let fmt) = sc["format"],
              case .bool(let recognized) = fmt["recognized"] else {
            Issue.record("format.recognized field missing"); return
        }
        #expect(recognized == true)
        guard case .string(let fmtName) = fmt["name"] else {
            Issue.record("format.name missing"); return
        }
        #expect(fmtName == "MOOT JSON")
    }

    // MARK: - importPlan classifies mixed file correctly, zero estate mutation

    @Test("D1-T4: importPlan classifies mixed file (valid+dup+invalid); zero estate mutation")
    func importPlanClassifiesMixedFile() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Seed the estate with 2 records by executing a clean import first.
        // Those record IDs become duplicates when re-planned via the mixed file.
        let dupID0 = "dup-\(UUID().uuidString)"
        let dupID1 = "dup-\(UUID().uuidString)"
        let cleanSeed = try scratch.writeSeedFile(recordCount: 2, prefix: "seed4",
                                                   ids: [dupID0, dupID1])
        let seedPlan = await coord.importPlan(bookmark: Data(cleanSeed.absoluteString.utf8), now: testNow)
        guard let seedToken = extractPlanToken(seedPlan) else {
            Issue.record("planToken missing from seed plan"); return
        }
        let seedExec = await coord.importExecute(planToken: seedToken, now: testNow)
        guard let seedJobID = extractJobID(seedExec) else {
            Issue.record("jobID missing from seed exec"); return
        }
        guard let seedState = await pollJobToCompletion(coord: coord, jobID: seedJobID) else {
            Issue.record("Seed import timed out"); return
        }
        #expect(seedState == "completed")

        let countBefore = try await estateDrawerCount(scratch.kit, scratch.handle)

        // Write mixed file: 3 valid new + 2 duplicates (already in estate) + 1 invalid.
        let mixedURL = try scratch.writeMixedSeedFile(
            validCount: 3,
            invalidCount: 1,
            duplicateIDs: [dupID0, dupID1]
        )
        let result = await coord.importPlan(bookmark: Data(mixedURL.absoluteString.utf8), now: testNow)
        #expect(assertContentFrame(result))
        #expect(structuredField(result, "outcome") == "planned",
                "Expected planned, got: \(String(describing: structuredField(result, "outcome")))")

        guard let plan = extractPlan(result), case .object(let p) = plan else {
            Issue.record("plan field missing"); return
        }

        // candidateCount = 6 total records (3 valid + 2 dup + 1 invalid).
        if case .integer(let cand) = p["candidateCount"] {
            #expect(Int(cand) == 6, "Expected candidateCount=6, got \(cand)")
        }

        // Plan invariant: estimatedTransfer + policyExclusion <= candidateCount.
        if case .integer(let est) = p["estimatedTransferCount"],
           case .integer(let excl) = p["policyExclusionCount"],
           case .integer(let cand) = p["candidateCount"] {
            #expect(est + excl <= cand, "Invariant violated: est+excl=\(est+excl) > cand=\(cand)")
        }

        // executionPermitted must be false: file has duplicates and/or invalids.
        if case .bool(let permitted) = p["executionPermitted"] {
            #expect(permitted == false, "executionPermitted should be false for mixed file")
        }

        // ZERO ESTATE MUTATION: importPlan is read-only.
        let countAfter = try await estateDrawerCount(scratch.kit, scratch.handle)
        #expect(countAfter == countBefore,
                "Estate mutated during importPlan: before=\(countBefore), after=\(countAfter)")
    }

    // MARK: - plan invariant holds for a clean file

    @Test("D1-T5: importPlan invariant estimatedTransfer+exclusion <= candidateCount (clean file)")
    func importPlanInvariantHolds() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()
        let seedURL = try scratch.writeSeedFile(recordCount: 5)
        let result = await coord.importPlan(bookmark: Data(seedURL.absoluteString.utf8), now: testNow)
        #expect(structuredField(result, "outcome") == "planned")
        guard let plan = extractPlan(result), case .object(let p) = plan else {
            Issue.record("plan missing"); return
        }
        if case .integer(let est) = p["estimatedTransferCount"],
           case .integer(let excl) = p["policyExclusionCount"],
           case .integer(let cand) = p["candidateCount"] {
            #expect(est + excl <= cand)
            #expect(Int(est) == 5, "Expected 5 in estimatedTransferCount, got \(est)")
        }
        if case .bool(let permitted) = p["executionPermitted"] {
            #expect(permitted == true, "Clean file should be executionPermitted=true")
        }
    }
}
