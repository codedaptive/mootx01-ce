// DataRetentionTests+UninstallMatrix.swift
//
// The uninstall remove-data decision matrix.
// Part of the DataRetentionTests suite (described in DataRetentionTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension DataRetentionTests {

    // MARK: - Uninstall decision matrix

    @Test("non-interactive without purge leaves data")
    func nonInteractiveLeaves() {
        let d = DataRetention.decideDataRemoval(
            purge: false, yes: false, interactive: false,
            offer: neverCalled, confirm: neverCalled)
        guard case .leave = d else {
            Issue.record("expected .leave, got \(d)")
            return
        }
    }

    @Test("--yes alone still leaves data (historical automation contract)")
    func yesAloneLeaves() {
        let d = DataRetention.decideDataRemoval(
            purge: false, yes: true, interactive: false,
            offer: neverCalled, confirm: neverCalled)
        guard case .leave = d else {
            Issue.record("expected .leave, got \(d)")
            return
        }
    }

    @Test("--purge --yes trashes without prompting")
    func purgeYesTrashes() {
        let d = DataRetention.decideDataRemoval(
            purge: true, yes: true, interactive: false,
            offer: neverCalled, confirm: neverCalled)
        #expect(d == .trash)
    }

    @Test("--purge without --yes on a non-TTY leaves data")
    func purgeNonInteractiveLeaves() {
        let d = DataRetention.decideDataRemoval(
            purge: true, yes: false, interactive: false,
            offer: neverCalled, confirm: neverCalled)
        guard case .leave = d else {
            Issue.record("expected .leave, got \(d)")
            return
        }
    }

    @Test("interactive offer declined leaves data")
    func offerDeclinedLeaves() {
        let d = DataRetention.decideDataRemoval(
            purge: false, yes: false, interactive: true,
            offer: { false }, confirm: neverCalled)
        guard case .leave = d else {
            Issue.record("expected .leave, got \(d)")
            return
        }
    }

    @Test("interactive offer accepted still requires typed yes")
    func offerAcceptedNeedsConfirm() {
        let aborted = DataRetention.decideDataRemoval(
            purge: false, yes: false, interactive: true,
            offer: { true }, confirm: { false })
        #expect(aborted == .aborted)
        let trashed = DataRetention.decideDataRemoval(
            purge: false, yes: false, interactive: true,
            offer: { true }, confirm: { true })
        #expect(trashed == .trash)
    }

    @Test("--purge interactive skips the offer but confirms")
    func purgeInteractiveConfirms() {
        let d = DataRetention.decideDataRemoval(
            purge: true, yes: false, interactive: true,
            offer: neverCalled, confirm: { true })
        #expect(d == .trash)
    }

    @Test("--yes without --purge on a TTY leaves data and never offers")
    func yesInteractiveLeavesWithoutOffer() {
        let d = DataRetention.decideDataRemoval(
            purge: false, yes: true, interactive: true,
            offer: neverCalled, confirm: neverCalled)
        #expect(d == .leave("estate data left in place (--yes without --purge; pass --purge --yes to remove)"))
    }
}
