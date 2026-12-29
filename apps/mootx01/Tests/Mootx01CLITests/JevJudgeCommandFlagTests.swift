// JevJudgeCommandFlagTests.swift
//
// `mootx01 jev-judge` argument parsing: the flag suite. The
// estate-backed tests are in JevJudgeCommandTests.swift.

import ArgumentParser
import Foundation
import Testing
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

@Suite("Jev judge command flags")
struct JevJudgeCommandFlagTests {
    @Test("--allow-plaintext-key parses")
    func allowPlaintextKeyParses() throws {
        let command = try JevJudgeCommand.parse(["on", "--key-stdin", "--allow-plaintext-key"])
        #expect(command.allowPlaintextKey && command.keyStdin && command.judge == "on")
        #expect(try JevJudgeCommand.parse([]).allowPlaintextKey == false)
    }
}
