// ServeResidencyTests+StartupOnceSource.swift
//
// Group (d): a source-text guard over ServeCommand.swift, read by its path from
// #filePath, so this file stays directly in MootInstallerCoreTests.
// Part of the ServeResidencyTests suite (described in ServeResidencyTests.swift).

import Testing
import Foundation
import MootEstateOpen
import PersistenceKit

extension ServeResidencyTests {

    // MARK: - (d) startup-once source-text guard

    /// ServeCommand.swift, as lines. ServeCommand is in the executable target,
    /// which this test target cannot import, so `run` is checked as text.
    private func serveCommandLines() throws -> [String] {
        let here = URL(fileURLWithPath: #filePath)
        let source = here
            .deletingLastPathComponent()   // strip the file name
            .deletingLastPathComponent()   // MootInstallerCoreTests
            .deletingLastPathComponent()   // Tests
            .appendingPathComponent("Sources/mootx01/Commands/ServeCommand.swift")
        return try String(contentsOf: source, encoding: .utf8)
            .split(separator: "\n", omittingEmptySubsequences: false)
            .map(String.init)
    }

    /// Lines that are code, not comments. A doc comment that names
    /// `ServeResidency.parse(` is not a second call.
    private func codeLines(_ lines: [String]) -> [String] {
        lines.filter { !$0.trimmingCharacters(in: .whitespaces).hasPrefix("//") }
    }

    /// How many times `needle` occurs in `lines` (several per line count each).
    private func occurrences(of needle: String, in lines: [String]) -> Int {
        lines.reduce(0) { $0 + ($1.components(separatedBy: needle).count - 1) }
    }

    /// `run` parses the environment value exactly once. A second parse would log
    /// the refusal twice, and two parses could disagree if the environment
    /// changed between them.
    @Test func serveParsesResidencyExactlyOnce() throws {
        let code = codeLines(try serveCommandLines())
        #expect(occurrences(of: "ServeResidency.parse(", in: code) == 1,
                "ServeCommand.swift must call ServeResidency.parse( exactly once")
    }

    /// `run` applies the budget to the process-wide ledger exactly once. The
    /// ledger is shared by every estate this process mounts, so it is configured
    /// at startup and never per estate.
    @Test func serveAppliesToTheSharedLedgerExactlyOnce() throws {
        let code = codeLines(try serveCommandLines())
        let applies = occurrences(of: ".apply(to: .shared", in: code)
            + occurrences(of: ".apply(to: ResidentMemoryLedger.shared", in: code)
        #expect(applies == 1,
                "ServeCommand.swift must apply the residency budget to ResidentMemoryLedger.shared exactly once")
    }

    /// `run` resolves the budget against this host's physical memory. A fraction
    /// budget is a share of that figure, and a literal `0` means undetectable,
    /// which leaves a fraction budget with no cap.
    @Test func serveAppliesWithThisHostsPhysicalMemory() throws {
        let code = codeLines(try serveCommandLines())
        let applyLine = code.first { $0.contains(".apply(to: .shared") }
        #expect(applyLine?.contains("physicalMemoryBytes: ProcessInfo.processInfo.physicalMemory)") == true,
                "ServeCommand.swift must pass ProcessInfo.processInfo.physicalMemory to the shared-ledger apply")
    }

    /// The apply comes before the first EstateConfiguration is built, so the cap
    /// is in force before any backend opens a store that could charge the ledger.
    @Test func serveAppliesBeforeAnyBackendIsOpened() throws {
        let code = codeLines(try serveCommandLines())
        let applyLine = code.firstIndex {
            $0.contains(".apply(to: .shared") || $0.contains(".apply(to: ResidentMemoryLedger.shared")
        }
        let firstConfiguration = code.firstIndex { $0.contains("EstateConfiguration(") }
        #expect(applyLine != nil, "ServeCommand.swift must apply the residency budget")
        #expect(firstConfiguration != nil, "ServeCommand.swift must build an EstateConfiguration")
        if let applyLine, let firstConfiguration {
            #expect(applyLine < firstConfiguration,
                    "the ledger must be configured before the first EstateConfiguration is built")
        }
    }

    /// The refusal line the parse returns is logged by `run`; the parse itself
    /// does not log. Both EstateConfigurations carry the hint and neither
    /// carries a budget, and ServeCommand.swift names no `parseResidencyConfig`.
    /// Comments are included in this check on purpose: a comment naming that
    /// symbol would be a stale comment.
    @Test func serveNoLongerRoutesTheBudgetThroughEstateConfiguration() throws {
        let lines = try serveCommandLines()
        #expect(occurrences(of: "residentIndexBudget", in: lines) == 0,
                "ServeCommand.swift must not pass or mention residentIndexBudget: admission reads the ledger")
        #expect(occurrences(of: "parseResidencyConfig", in: lines) == 0,
                "ServeCommand.parseResidencyConfig moved to ServeResidency.parse")
        #expect(occurrences(of: "residencyHint:", in: codeLines(lines)) == 2,
                "both EstateConfigurations (in-memory and sqlite) must carry residencyHint:")
    }

    /// `run` surfaces the refusal line on the operator's stderr: a parse that
    /// returns a warning nobody logs is the silent fallback the grammar forbids.
    @Test func serveLogsTheResidencyWarning() throws {
        let code = codeLines(try serveCommandLines())
        #expect(code.contains { $0.contains(".warning") },
                "ServeCommand.swift must log the ServeResidency warning to Logging.stderr")
    }
}
