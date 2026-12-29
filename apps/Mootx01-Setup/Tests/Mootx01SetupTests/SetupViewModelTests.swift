// SetupViewModelTests.swift
//
// Unit tests for SetupViewModel.convergenceTargetIDs(for:), used by the shipped
// convergenceGroups path: which clients are re-converged without prompting when
// detection completes, independent of the interactive selection UI. Already-wired
// clients are targeted even though detect() pre-deselects them; the outcome is
// reported in the window. These tests do not spawn the `mootx01` subprocess.

import Testing
import MootInstallerCore
@testable import Mootx01Setup

@Suite("SetupViewModel convergence targeting")
struct SetupViewModelTests {

    private func client(_ id: String) -> MCPClient {
        guard let found = MCPClients.supported.first(where: { $0.id == id }) else {
            fatalError("test fixture references an unknown client id: \(id)")
        }
        return found
    }

    private func item(_ id: String, selected: Bool, detected: Bool, wired: Bool) -> ClientItem {
        ClientItem(client: client(id), isSelected: selected, isDetected: detected, isAlreadyWired: wired)
    }

    @Test("already-wired clients are included regardless of selection state")
    func alreadyWiredIncludedRegardlessOfSelection() {
        let items = [
            // Detected and already wired (e.g. via the plugin), so detect()
            // leaves it unselected.
            item("claude-code", selected: false, detected: true, wired: true),
        ]
        #expect(SetupViewModel.convergenceTargetIDs(for: items) == ["claude-code"])
    }

    @Test("a newly-detected, unwired, unselected client is NOT included")
    func newUnselectedClientNotIncluded() {
        let items = [
            item("cursor", selected: false, detected: true, wired: false),
        ]
        #expect(SetupViewModel.convergenceTargetIDs(for: items).isEmpty,
                "a genuinely new connection must go through the interactive flow, not silent convergence")
    }

    @Test("a newly-detected client the user selected is NOT double-converged here")
    func selectedButNotYetWiredClientNotIncluded() {
        let items = [
            item("cursor", selected: true, detected: true, wired: false),
        ]
        #expect(SetupViewModel.convergenceTargetIDs(for: items).isEmpty,
                "install() already handles the user's selection; convergence is only for already-wired clients")
    }

    @Test("a clean machine with nothing detected converges nothing")
    func nothingDetectedConvergesNothing() {
        let items = [
            item("cursor", selected: false, detected: false, wired: false),
            item("codex", selected: false, detected: false, wired: false),
        ]
        #expect(SetupViewModel.convergenceTargetIDs(for: items).isEmpty)
    }

    @Test("mixed fixture: only the already-wired clients are targeted")
    func mixedFixtureTargetsOnlyAlreadyWired() {
        let items = [
            item("claude-code", selected: false, detected: true, wired: true),
            item("cursor", selected: true, detected: true, wired: false),
            item("codex", selected: false, detected: false, wired: false),
        ]
        #expect(SetupViewModel.convergenceTargetIDs(for: items) == ["claude-code"])
    }

    @Test("multiple already-wired clients are all targeted")
    func multipleAlreadyWiredClientsAllTargeted() {
        let items = [
            item("claude-code", selected: false, detected: true, wired: true),
            item("codex", selected: false, detected: true, wired: true),
        ]
        #expect(SetupViewModel.convergenceTargetIDs(for: items) == ["claude-code", "codex"])
    }

    @Test("empty client list converges nothing")
    func emptyClientListConvergesNothing() {
        #expect(SetupViewModel.convergenceTargetIDs(for: []).isEmpty)
    }
}
