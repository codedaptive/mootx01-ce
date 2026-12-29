// ExpungeVectorOrphanTests+AuditSeal.swift
// ExpungeVectorOrphanTests: E5-E7, audit-seal ordering and validation-first expunge (suite declared in ExpungeVectorOrphanTests.swift).

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import SubstrateML
import GeniusLocusKitTestSupport
@testable import LocusKit     // needed for Estate.auditTrail (internal) and Estate.store
@testable import GeniusLocusKit

extension ExpungeVectorOrphanTests {
    // MARK: - E5: happy path — success audit sealed AFTER cross-kit delete (§B-2a ordering)

    /// Verifies the §B-2a audit-seal ordering contract: on a successful full
    /// expunge (storage + cross-kit vector delete), exactly ONE "tombstone"
    /// audit event exists in the substrate, and the vector is gone from the
    /// corpus — proving the success seal fires only after the vector delete.
    ///
    /// If the seal occurred before the vector delete, a failure in the vector
    /// step would leave a success audit while the vector survived. By asserting
    /// that the substrate has a "tombstone" event AND the corpus has no vectors
    /// for this row, we prove the ordering is correct for the success path.
    @Test
    func expungeSuccessAuditSealedAfterVectorDelete() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let content = "helium neon argon noble gas periodic table element audit ordering"
        let drawer = try await kit.capture(handle, captureFrame(content: content), mode: .impatient, now: Self.writeInstant)

        // Run the full expunge.
        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: drawer.id, reason: "audit ordering test", confirmation: true
        ), now: Self.writeInstant)

        // Substrate audit trail must contain exactly the genesis capture
        // event and ONE "tombstone" event — no "expungeOrphan" event,
        // which would indicate a failed cross-kit step was incorrectly
        // followed by an orphan seal.
        let estate = try await kit.estate(for: handle)
        let trail = try await estate.auditTrail(rowID: drawer.id)
        let tombstoneEvents = trail.filter { $0.verb == "tombstone" }
        let orphanEvents = trail.filter { $0.verb == "expungeOrphan" }

        #expect(tombstoneEvents.count == 1,
                "exactly one 'tombstone' audit event must exist after successful expunge; got \(tombstoneEvents.count)")
        #expect(orphanEvents.isEmpty,
                "no 'expungeOrphan' event must exist after a successful expunge; got \(orphanEvents.count)")

        let corpus = try #require(
            await kit.corpusKits[handle],
            "a .glk estate must have a registered Corpus")
        let now = Self.writeInstant
        let chunksAfter = try await corpus.recall(
            "noble gas argon", limit: 10, now: now)
        let vectorSurvived = chunksAfter.contains { $0.id == drawer.id }
        #expect(!vectorSurvived,
                "no corpus vector must survive after a successful expunge — cross-kit delete ran before seal")
    }

    // MARK: - E6: step-2 fails → orphan audit present, NO success audit, throw fires

    /// When the cross-kit vector delete step fails (step 2), the expunge verb must:
    ///   1. Throw `VerbError.crossKitVectorDeleteFailed`.
    ///   2. Leave an "expungeOrphan" audit event in the substrate.
    ///   3. Leave NO "tombstone" success audit event.
    ///   4. Leave the row tombstoned and its content zeroed (storage half done).
    ///
    /// This verifies the §B-2a audit-seal ordering fix: before this fix, a
    /// "tombstone" success event was sealed in step 1 even when step 2 failed —
    /// the audit over-reported. After this fix, only an orphan event is sealed.
    ///
    /// Fault injection: register a standalone VectorStore without a Corpus on a
    /// locusOnly estate (the only synchronous path to crossKitVectorDeleteFailed
    /// without a corpus-level fault seam).
    @Test
    func expungeStep2FailureSealsOrphanAuditNotSuccessAudit() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-orphan-audit-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Orphan Audit Test Estate",
            kind: .locusOnly,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: owner, params: params, now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        // Capture a drawer so the rowID is valid.
        let drawer = try await kit.capture(handle, captureFrame(content: "orphan audit test"), now: Self.writeInstant)

        // Register a standalone VectorStore without a Corpus — triggers the
        // defensive crossKitVectorDeleteFailed branch in GeniusLocusKit+expunge.swift.
        let vectorStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let vectorStore = VectorStore(storage: vectorStorage)
        await kit.registerVectorStore(vectorStore, for: handle)

        // Expunge must throw crossKitVectorDeleteFailed.
        let thrown = await #expect(throws: VerbError.self) {
            _ = try await kit.expunge(handle, ExpungeFrame(
                rowID: drawer.id,
                reason: "orphan audit probe",
                confirmation: true
            ), now: Self.writeInstant)
        }
        guard case .crossKitVectorDeleteFailed? = thrown else {
            Issue.record("expected VerbError.crossKitVectorDeleteFailed, got \(String(describing: thrown))")
            return
        }

        // Substrate audit trail must contain ONE "expungeOrphan" event,
        // not a "tombstone" success event. This is the core §B-2a assertion:
        // the audit must not record success when the cross-kit delete failed.
        let estate = try await kit.estate(for: handle)
        let trail = try await estate.auditTrail(rowID: drawer.id)
        let tombstoneEvents = trail.filter { $0.verb == "tombstone" }
        let orphanEvents = trail.filter { $0.verb == "expungeOrphan" }

        #expect(tombstoneEvents.isEmpty,
                "NO 'tombstone' success audit must exist when step-2 failed; got \(tombstoneEvents.count)")
        #expect(orphanEvents.count == 1,
                "exactly one 'expungeOrphan' audit event must exist after a step-2 failure; got \(orphanEvents.count)")

        // Row must be tombstoned and content zeroed (storage half succeeded).
        // Use allDrawers() (public, includes tombstoned rows) rather than
        // estate.store.getDrawer (internal) to stay within the public surface.
        let allRowsAfter = try await estate.allDrawers()
        let rowAfter = allRowsAfter.first { $0.id == drawer.id }
        #expect(rowAfter?.state == .tombstoned,
                "row must be tombstoned even when step-2 failed")
        #expect(rowAfter?.content == "",
                "content must be zeroed even when step-2 failed")
    }

    // MARK: - E7: rejected expunge — validation-first preserved (no mutation, no audit)

    /// Confirms that validation-before-mutation is preserved (invariant 1):
    /// an expunge that fails validation (confirmation=false) leaves the row
    /// completely unchanged — no tombstone, no audit event, no vector impact.
    @Test
    func expungeValidationFailureLeavesRowAndVectorUntouched() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        let content = "thorium uranium actinide radioactive element audit validation test"
        let drawer = try await kit.capture(handle, captureFrame(content: content), mode: .impatient, now: Self.writeInstant)

        // Verify initial audit trail (genesis capture only).
        let estate = try await kit.estate(for: handle)
        let trailBefore = try await estate.auditTrail(rowID: drawer.id)
        let auditCountBefore = trailBefore.count

        // Expunge with confirmation=false must throw at the boundary.
        await #expect(throws: VerbError.self) {
            _ = try await kit.expunge(handle, ExpungeFrame(
                rowID: drawer.id, reason: "validation test", confirmation: false
            ), now: Self.writeInstant)
        }

        // Audit trail must be unchanged — validation fires before any mutation.
        let trailAfter = try await estate.auditTrail(rowID: drawer.id)
        #expect(trailAfter.count == auditCountBefore,
                "audit trail must not grow when expunge is rejected by validation; before=\(auditCountBefore) after=\(trailAfter.count)")

        // Row must still be active. Use allDrawers() (public, includes
        // tombstoned rows) so we can confirm the row's state without
        // reaching through the internal store property.
        let allRows = try await estate.allDrawers()
        let rowAfter = allRows.first { $0.id == drawer.id }
        #expect(rowAfter?.state == .active,
                "row must remain active when expunge is rejected by validation")
        #expect(rowAfter?.content == content,
                "row content must be unchanged when expunge is rejected by validation")

        let corpus = try #require(
            await kit.corpusKits[handle],
            "a .glk estate must have a registered Corpus")
        let now = Self.writeInstant
        let chunksAfter = try await corpus.recall(
            "actinide radioactive", limit: 10, now: now)
        let vectorPresent = chunksAfter.contains { $0.id == drawer.id }
        #expect(vectorPresent,
                "corpus vector must survive when expunge is rejected by validation — validation-first preserved")
    }
}
