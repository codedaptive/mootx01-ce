// JevJudgeCommandTests.swift
//
// `mootx01 jev-judge`: an unset setting prints off (default) with no key, a
// key and the switch write the estate's rows and print the line read back
// (never the key), a key on this plaintext fixture needs --allow-plaintext-key,
// a clear removes the key row, and a refused change is
// refused with the rows unchanged. Run against a
// fixture estate database, never a live one; the key is a canned fixture
// string.

import ArgumentParser
import Foundation
import Testing
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

@Suite("Jev judge command")
struct JevJudgeCommandTests {

    /// A made-up key shape; no real key appears in any test.
    private let fixtureKey = "fixture-key-0001"

    @Test("show, set and clear with the Rust port's words; a refusal writes nothing and never shows the key")
    func showSetClear() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("jev-judge-cli-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        let table = EstatePreferenceTable(storage: storage)
        // A real estate always carries PersistenceKit's migrations ledger (the
        // estate open creates it); a bare fixture file gets it from `ensure()`.
        try await table.ensure()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        #expect(try await jevJudgeOutput(judge: nil, key: nil, clearKey: false, allowPlaintextKey: false, table: table, now: now)
                == "jev_judge off (default); key not set")
        // The fixture is a plaintext estate: a key needs the opt-in, and the
        // refusal names the flag, never the key.
        #expect(table.storesInClear)
        do {
            _ = try await jevJudgeOutput(judge: nil, key: fixtureKey, clearKey: false, allowPlaintextKey: false, table: table, now: now)
            Issue.record("a key on a plaintext estate without the opt-in must be refused")
        } catch {
            #expect("\(error)".contains("--allow-plaintext-key") && !"\(error)".contains(fixtureKey))
        }
        #expect(try await table.value(.jevJudgeKey) == nil)
        let keyed = try await jevJudgeOutput(judge: nil, key: fixtureKey, clearKey: false, allowPlaintextKey: true, table: table, now: now)
        #expect(keyed == "jev_judge off (default); key set")
        #expect(!keyed.contains(fixtureKey))
        #expect(try await jevJudgeOutput(judge: "on", key: nil, clearKey: false, allowPlaintextKey: false, table: table, now: now)
                == "jev_judge on (setting); key set")
        #expect(try await table.value(.jevJudgeKey) == fixtureKey)
        #expect(try await jevJudgeOutput(judge: nil, key: nil, clearKey: true, allowPlaintextKey: false, table: table, now: now)
                == "jev_judge on (setting); key not set")
        #expect(try await table.value(.jevJudgeKey) == nil)
        #expect(try await jevJudgeOutput(judge: "off", key: nil, clearKey: false, allowPlaintextKey: false, table: table, now: now)
                == "jev_judge off (setting); key not set")
        do {
            _ = try await jevJudgeOutput(judge: "maybe", key: nil, clearKey: false, allowPlaintextKey: false, table: table, now: now)
            Issue.record("an unknown switch must be refused")
        } catch {
            #expect("\(error)" == "fact_judge_jev.switch must be on or off")
        }
        do {
            _ = try await jevJudgeOutput(judge: nil, key: "has space", clearKey: false, allowPlaintextKey: true, table: table, now: now)
            Issue.record("a key outside visible ASCII must be refused")
        } catch {
            #expect("\(error)" == "the Jev key must be visible ASCII characters, with no spaces")
        }
        #expect(try await table.values() == [.jevJudgeSwitch: "off"])
        await storage.close()
    }

    @Test("an estate that cannot be chosen keeps its own error; only a preferences failure is reworded")
    func estateErrorsKeepTheirText() async throws {
        let command = try JevJudgeCommand.parse(["--db", "nosuch-estate-\(UUID().uuidString)"])
        do {
            try await command.run()
            Issue.record("an unregistered estate must be refused")
        } catch {
            #expect(!(error is ExitCode), "the estate error reaches the parser with its own text")
            #expect(!"\(error)".contains(JevJudgeCommand.unreadable))
        }
    }
}
