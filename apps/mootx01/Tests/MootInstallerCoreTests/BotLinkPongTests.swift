// BotLinkPongTests.swift
//
// MootInstallerCoreTests: parsing of the daemon's pong line.

import Foundation
import Testing

@testable import MootInstallerCore

// MARK: - Pong parsing

@Suite("BotLink — pong parsing")
struct BotLinkPongTests {

    @Test("the live daemon's pong line parses into estate/estateId/build")
    func livePongShape() {
        // Verbatim shape captured from the live daemon.
        let parsed = BotLink.parsePong(
            "pong: estate  [797B75F6-9685-4050-90B7-8A10085CA456] is live — build 20260812180424/6bae5a30")
        #expect(parsed.estate == nil, "an empty estate name is omitted, not invented")
        #expect(parsed.estateId == "797B75F6-9685-4050-90B7-8A10085CA456")
        #expect(parsed.build == "20260812180424/6bae5a30")

        let named = BotLink.parsePong(
            "pong: estate work [ABC-123] is live — build 1/2")
        #expect(named.estate == "work")
        #expect(named.estateId == "ABC-123")
        #expect(named.build == "1/2")
    }

    @Test("a non-pong payload yields no fields (nothing invented)")
    func garbagePongOmitsAll() {
        let parsed = BotLink.parsePong("some unrelated text")
        #expect(parsed.estate == nil)
        #expect(parsed.estateId == nil)
        #expect(parsed.build == nil)
    }

    @Test("advisory lines never leak into build — parse is head-line-only (G-1)")
    func multiLinePongAdvisoriesDoNotLeakIntoBuild() {
        // runEstatePing appends up to two OPT-IN-AND-LIVE advisory lines to
        // the same text payload (ToolDispatch: version_skew on skew,
        // update_available on the first ping of every TTL window). A parser
        // that scans the whole text swallows them into `build` while every
        // exit-0/strict-JSON gate stays green — exact equality is the only
        // assertion that catches it.
        let parsed = BotLink.parsePong("""
        pong: estate work [ABC-123] is live — build 20260812180424/6bae5a30
        version_skew: server 1.1.4 vs client 1.1.2
        update_available: 1.1.5
        """)
        #expect(parsed.build == "20260812180424/6bae5a30")
        #expect(parsed.estate == "work")
        #expect(parsed.estateId == "ABC-123")
        #expect(parsed.advisories == [
            "version_skew: server 1.1.4 vs client 1.1.2",
            "update_available: 1.1.5",
        ], "advisory lines are surfaced separately (ping forwards them to stderr), never inside a field")
    }
}
