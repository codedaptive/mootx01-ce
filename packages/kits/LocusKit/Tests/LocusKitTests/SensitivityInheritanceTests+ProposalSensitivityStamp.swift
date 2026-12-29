// SensitivityInheritanceTests+ProposalSensitivityStamp.swift: the proposal sensitivity stamp (§D.2) tests of SensitivityInheritanceTests.

import Foundation
import Testing
import SubstrateKernel
@testable import LocusKit

extension SensitivityInheritanceTests {

    // MARK: - proposal sensitivity stamp (§D.2)

    @Test("propose stamps proposal adjectiveBitmap bits 6–11 with target drawer's sensitivity")
    func propose_inheritsTargetSensitivity() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-prop-sens-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        defer { try? FileManager.default.removeItem(at: dir) }

        // Capture a restricted drawer and propose against it.
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        let frame = CaptureFrame(
            content: "restricted knowledge",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "005"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v1",
            sensitivity: .restricted
        )
        let target = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(target.adjectiveSensitivity == .restricted,
                "target drawer must carry .restricted tier")

        let proposal = try await estate.propose(
            ProposeFrame(
                target: target.id,
                kind: .mutateDrawer,
                justification: "test"
            ),
            now: Date(timeIntervalSince1970: 1_700_000_000)
        )

        // Proposal's adjective sensitivity bits 6–11 must reflect the target's tier.
        #expect(proposal.adjectiveSensitivity == .restricted,
                "proposal must inherit target drawer's .restricted sensitivity in bits 6–11")
    }

    @Test("propose on a normal target leaves proposal sensitivity at .normal")
    func propose_normalTargetLeavesNormalSensitivity() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-prop-norm-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        defer { try? FileManager.default.removeItem(at: dir) }

        let estate = try await Estate.create(
            storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        let frame = CaptureFrame(
            content: "normal knowledge",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "005"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v1"
            // sensitivity defaults to .normal
        )
        let target = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        let proposal = try await estate.propose(
            ProposeFrame(target: target.id, kind: .mutateDrawer, justification: "test"),
            now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        #expect(proposal.adjectiveSensitivity == .normal,
                "proposal against a .normal target must carry .normal sensitivity")
    }

    @Test("propose on a secret target stamps proposal with .secret sensitivity")
    func propose_secretTargetStampsSecret() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-prop-secret-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        defer { try? FileManager.default.removeItem(at: dir) }

        let estate = try await Estate.create(
            storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        let frame = CaptureFrame(
            content: "secret knowledge",
            channel: .typed,
            room: "classified",
            latticeAnchor: LatticeAnchor(udcCode: "005"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v1",
            sensitivity: .secret
        )
        let target = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        let proposal = try await estate.propose(
            ProposeFrame(target: target.id, kind: .mutateDrawer, justification: "test"),
            now: Date(timeIntervalSince1970: 1_700_000_000)
        )
        #expect(proposal.adjectiveSensitivity == .secret,
                "proposal against a .secret target must carry .secret sensitivity")
    }
}
