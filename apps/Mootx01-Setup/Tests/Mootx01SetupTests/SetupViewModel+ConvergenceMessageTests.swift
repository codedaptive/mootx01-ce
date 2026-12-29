// SetupViewModel+ConvergenceMessageTests.swift
//
// ConvergenceDepthTests' tests of convergenceMessageLines(for:bundle:locale:)
// against the English table in Bundle.module.

import Foundation
import Testing
@testable import Mootx01Setup

extension ConvergenceDepthTests {

    @Test("reinstalled, two clients: names joined as a list with their depths, then the hint")
    func reinstalledTwoClientsRendersList() {
        let outcome = ConvergenceOutcome.reinstalled([
            ConvergedClient(displayName: "Claude Code", depth: .plugin),
            ConvergedClient(displayName: "Cursor", depth: .server),
        ])
        #expect(SetupViewModel.convergenceMessageLines(
            for: outcome, bundle: Bundle.module, locale: Locale(identifier: "en")) == [
            "reinstalled match existing settings: Claude Code (plugin) and Cursor (server)",
            "run mootx01 install to change settings level",
        ])
    }

    @Test("reinstalled, one client: the single entry, then the hint")
    func reinstalledOneClientRendersEntry() {
        let outcome = ConvergenceOutcome.reinstalled([
            ConvergedClient(displayName: "Cursor", depth: .server),
        ])
        #expect(SetupViewModel.convergenceMessageLines(
            for: outcome, bundle: Bundle.module, locale: Locale(identifier: "en")) == [
            "reinstalled match existing settings: Cursor (server)",
            "run mootx01 install to change settings level",
        ])
    }

    @Test("reinstalled at skills depth renders the word skills in parentheses")
    func reinstalledSkillsDepthRendersSkills() {
        let outcome = ConvergenceOutcome.reinstalled([
            ConvergedClient(displayName: "Cursor", depth: .skills),
        ])
        #expect(SetupViewModel.convergenceMessageLines(
            for: outcome, bundle: Bundle.module, locale: Locale(identifier: "en")) == [
            "reinstalled match existing settings: Cursor (skills)",
            "run mootx01 install to change settings level",
        ])
    }

    @Test("issue: the header, then the CLI lines verbatim")
    func issueLinesPassThroughVerbatim() {
        let outcome = ConvergenceOutcome.issue(["mootx01 install exited 1", "boom"])
        #expect(SetupViewModel.convergenceMessageLines(
            for: outcome, bundle: Bundle.module, locale: Locale(identifier: "en")) == [
            "Could not reinstall existing connections:",
            "mootx01 install exited 1",
            "boom",
        ])
    }

    @Test("partial: the reinstalled summary and hint, then the issue header and lines")
    func partialRendersReinstalledThenIssue() {
        let clients = [
            ConvergedClient(displayName: "Claude Code", depth: .plugin),
            ConvergedClient(displayName: "Cursor", depth: .server),
        ]
        let issue = ["mootx01 install exited 1", "boom"]
        let locale = Locale(identifier: "en")
        let lines = SetupViewModel.convergenceMessageLines(
            for: .partial(reinstalled: clients, issue: issue), bundle: Bundle.module, locale: locale)
        #expect(lines == [
            "reinstalled match existing settings: Claude Code (plugin) and Cursor (server)",
            "run mootx01 install to change settings level",
            "Could not reinstall existing connections:",
            "mootx01 install exited 1",
            "boom",
        ])
        // Contract: exactly the lines .reinstalled renders, then exactly the lines .issue renders.
        let reinstalledLines = SetupViewModel.convergenceMessageLines(
            for: .reinstalled(clients), bundle: Bundle.module, locale: locale)
        let issueLines = SetupViewModel.convergenceMessageLines(
            for: .issue(issue), bundle: Bundle.module, locale: locale)
        #expect(lines == reinstalledLines + issueLines)
    }
}
