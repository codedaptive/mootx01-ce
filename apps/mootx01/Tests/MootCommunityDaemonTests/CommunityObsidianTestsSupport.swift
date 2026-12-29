// CommunityObsidianTestsSupport.swift
//
// Shared helpers for the obsidian continuous-sync tests in the CommunityObsidianTests*.swift
// files: exportable capture, vault inspection, the integer structured-result reader, the
// status wait, and the suite's checkpoint-pairing assertion and dispatch builder. The
// string reader is Mootx01TestSupport's `structuredField`; the per-test scratch is in
// ObsidianScratch.swift.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory
import Mootx01TestSupport
import ServingLib

/// Fixed capture instant for drawers these tests file, keeping runs deterministic.
let obsidianDrawerCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// Capture an exportable drawer into the estate via kit.
///
/// Sets exportability = .public_ so VaultResidentService will write it to the vault.
func captureExportable(
    kit: GeniusLocusKit,
    handle: EstateHandle,
    content: String,
    subject: String? = nil
) async throws {
    _ = try await kit.capture(
        handle,
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "inbox",
            latticeAnchor: .udc("001"),
            addedBy: "obsidian-test",
            embeddingModelID: "test-model",
            exportability: .public_,   // privacy fence: only .public_ reaches vault
            wing: "test",
            subject: subject
        ),
        now: obsidianDrawerCaptureInstant
    )
}

/// Count .md files in the vault directory tree.
func countVaultMdFiles(_ vaultURL: URL) -> Int {
    guard let enumerator = FileManager.default.enumerator(
        at: vaultURL,
        includingPropertiesForKeys: [],
        options: [.skipsHiddenFiles]
    ) else { return 0 }
    return (enumerator.allObjects as? [URL])?.filter { $0.pathExtension == "md" }.count ?? 0
}

/// Extract an integer field from a tool result's structuredContent.
private func structuredIntField(_ result: JSONValue, _ key: String) -> Int? {
    guard case .object(let obj) = result,
          case .object(let sc) = obj["structuredContent"] else { return nil }
    if case .integer(let i) = sc[key] { return Int(i) }
    return nil
}

/// Waits for the projected state and, when requested, its paired checkpoint fields.
/// The deadline only bounds failure; a matching status returns immediately.
func awaitObsidianStatus(
    _ coordinator: CommunityObsidianCoordinator,
    states: Set<String> = ["idle"],
    requireCheckpoint: Bool = true
) async {
    let deadline = ContinuousClock.now.advanced(by: .seconds(5))
    while true {
        let status = await coordinator.status()
        let hasCheckpoint = structuredField(status, "checkpointAt") != nil
            && structuredIntField(status, "recordCount") != nil
        if let state = structuredField(status, "state"), states.contains(state),
           !requireCheckpoint || hasCheckpoint {
            return
        }
        guard ContinuousClock.now < deadline else {
            Issue.record("Obsidian status did not reach \(states.sorted()) within 5 seconds: \(status)")
            return
        }
        await Task.yield()
    }
}

extension CommunityObsidianTests {
    // MARK: - Helpers

    /// Assert checkpointAt and recordCount are both present or both absent
    /// in a status response's structuredContent.
    func assertCheckpointPairing(_ result: JSONValue, label: String) {
        guard case .object(let obj) = result,
              case .object(let sc) = obj["structuredContent"] else {
            Issue.record("\(label): missing structuredContent")
            return
        }
        let hasCA = sc["checkpointAt"] != nil
        let hasRC = sc["recordCount"] != nil
        #expect(hasCA == hasRC,
                "\(label): checkpointAt and recordCount must both be present or both absent")
    }

    /// Build a CommunityContractDispatch with the obsidian coordinator injected.
    func makeMockDispatch(scratch: ObsidianScratch) -> CommunityContractDispatch {
        let provState = CommunityProviderState(
            instanceIdentifier: UUID(),
            estateIdentifier: UUID()
        )
        let coord = scratch.makeCoordinator()
        return CommunityContractDispatch(
            state: provState,
            lifecycle: nil,
            capture: nil,
            review: nil,
            obsidian: coord
        )
    }
}
