// DataRetentionTests+InstallMatrix.swift
//
// The reinstall existing-database decision matrix.
// Part of the DataRetentionTests suite (described in DataRetentionTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension DataRetentionTests {

    // MARK: - Install existing-database decision matrix

    @Test("no flag, non-interactive: untouched (CI harness contract)")
    func noFlagNonInteractiveUntouched() {
        let d = DataRetention.decideExistingDb(
            flag: nil, yes: false, interactive: false,
            choose: neverCalled, confirm: neverCalled)
        guard case .untouched = d else {
            Issue.record("expected .untouched, got \(d)")
            return
        }
        // --yes alone must not pick a disposition for existing data.
        let dYes = DataRetention.decideExistingDb(
            flag: nil, yes: true, interactive: false,
            choose: neverCalled, confirm: neverCalled)
        guard case .untouched = dYes else {
            Issue.record("expected .untouched, got \(dYes)")
            return
        }
    }

    @Test("--reuse-db needs no confirmation")
    func reuseFlagDirect() {
        let d = DataRetention.decideExistingDb(
            flag: .reuse, yes: false, interactive: false,
            choose: neverCalled, confirm: neverCalled)
        #expect(d == .reuse)
    }

    @Test("--replace-db obeys the yes/interactive gates")
    func replaceFlagGates() {
        #expect(DataRetention.decideExistingDb(
            flag: .replace, yes: true, interactive: false,
            choose: neverCalled, confirm: neverCalled) == .replace)
        // Non-interactive without --yes: nobody can type the confirmation.
        let untouched = DataRetention.decideExistingDb(
            flag: .replace, yes: false, interactive: false,
            choose: neverCalled, confirm: neverCalled)
        guard case .untouched = untouched else {
            Issue.record("expected .untouched, got \(untouched)")
            return
        }
        #expect(DataRetention.decideExistingDb(
            flag: .replace, yes: false, interactive: true,
            choose: neverCalled, confirm: { false }) == .aborted)
        #expect(DataRetention.decideExistingDb(
            flag: .replace, yes: false, interactive: true,
            choose: neverCalled, confirm: { true }) == .replace)
    }

    @Test("interactive prompt drives reuse and replace paths")
    func interactivePromptPaths() {
        #expect(DataRetention.decideExistingDb(
            flag: nil, yes: false, interactive: true,
            choose: { false }, confirm: neverCalled) == .reuse)
        #expect(DataRetention.decideExistingDb(
            flag: nil, yes: false, interactive: true,
            choose: { true }, confirm: { true }) == .replace)
        #expect(DataRetention.decideExistingDb(
            flag: nil, yes: false, interactive: true,
            choose: { true }, confirm: { false }) == .aborted)
    }

    /// Security: under --yes with no explicit flag the prompt is never shown — the
    /// prompt's default (reuse, non-destructive) is taken, so a wrapper that
    /// runs `install --yes` with a TTY attached cannot block, and replace is
    /// unreachable without the explicit --replace-db flag. The typed
    /// destruction confirmation is skipped ONLY on the explicit
    /// --replace-db --yes automation path.
    @Test("--yes answers the prompt with reuse; replace needs the explicit flag")
    func yesAnswersPromptWithReuse() {
        // --yes + no flag + interactive: reuse, without ever prompting.
        #expect(DataRetention.decideExistingDb(
            flag: nil, yes: true, interactive: true,
            choose: neverCalled, confirm: neverCalled) == .reuse,
            "--yes must take the non-destructive default without prompting")
        // Explicit-flag path unchanged: --replace-db --yes skips confirm.
        #expect(DataRetention.decideExistingDb(
            flag: .replace, yes: true, interactive: true,
            choose: neverCalled, confirm: neverCalled) == .replace)
        // Explicit --replace-db WITHOUT --yes still gates on the typed
        // confirmation (destruction is never a silent default).
        #expect(DataRetention.decideExistingDb(
            flag: .replace, yes: false, interactive: true,
            choose: neverCalled, confirm: { false }) == .aborted)
    }
}
