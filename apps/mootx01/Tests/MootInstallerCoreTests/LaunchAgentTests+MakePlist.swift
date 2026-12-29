// LaunchAgentTests+MakePlist.swift
//
// The pure plist generator (LaunchAgent.makePlist + xmlEscape) and the daemon
// environment variables it carries.
// Part of the LaunchAgentTests suite (described in LaunchAgentTests.swift).

import Foundation
import Testing
@testable import MootInstallerCore

extension LaunchAgentTests {

    // MARK: - Plist generation (pure)

    @Test func makePlistContainsBinaryServeAndKeepAlive() throws {
        let plist = LaunchAgent.makePlist(
            label: "com.mootx01.mgr",
            programArguments: ["/Users/test/.mootx01/bin/moot-mgr", "serve"],
            stdoutPath: "/Users/test/.mootx01/logs/moot-mgr.out.log",
            stderrPath: "/Users/test/.mootx01/logs/moot-mgr.err.log"
        )
        #expect(plist.contains("<string>com.mootx01.mgr</string>"))
        #expect(plist.contains("<string>/Users/test/.mootx01/bin/moot-mgr</string>"))
        #expect(plist.contains("<string>serve</string>"))
        #expect(plist.contains("<key>RunAtLoad</key>"))
        #expect(plist.contains("<key>KeepAlive</key>"))
        // Interactive, not Background: a Background ProcessType clamps the
        // whole daemon to efficiency cores (20x slower imports, starved tool
        // responses). See makePlist doc comment.
        #expect(plist.contains("<string>Interactive</string>"))
        #expect(plist.contains("moot-mgr.out.log"))
        #expect(plist.contains("moot-mgr.err.log"))
        // A plist with no env dict must NOT emit an EnvironmentVariables key.
        #expect(!plist.contains("<key>EnvironmentVariables</key>"))
        // Well-formed enough to parse as a property list.
        let data = Data(plist.utf8)
        _ = try PropertyListSerialization.propertyList(from: data, format: nil)
    }

    @Test func daemonPlistCarriesEnvironmentVariables() throws {
        // The plist does not inject ARIA_MCP_STATS_STORE (R6):
        // the daemon resolves its stats store path from MootPaths directly.
        // The env carried here is what InstallCommand sets.
        let plist = LaunchAgent.makePlist(
            label: MootPaths.daemonLabel,
            programArguments: ["/Users/test/.mootx01/bin/mootx01", "serve"],
            stdoutPath: "/Users/test/.mootx01/logs/mootx01-daemon.out.log",
            stderrPath: "/Users/test/.mootx01/logs/mootx01-daemon.err.log",
            environmentVariables: [
                "MOOTX01_HTTP_PORT": "4242",
            ]
        )
        #expect(plist.contains("<string>com.mootx01.daemon</string>"))
        #expect(plist.contains("<key>EnvironmentVariables</key>"))
        #expect(plist.contains("<key>MOOTX01_HTTP_PORT</key>"))
        #expect(plist.contains("<string>4242</string>"))
        #expect(!plist.contains("ARIA_MCP_STATS_STORE"), "stats-store path no longer travels in the plist env (R6)")
        // Parses as a real plist and the env round-trips to the right values.
        let data = Data(plist.utf8)
        let obj = try PropertyListSerialization.propertyList(from: data, format: nil)
        let dict = try #require(obj as? [String: Any])
        let env = try #require(dict["EnvironmentVariables"] as? [String: String])
        #expect(env["MOOTX01_HTTP_PORT"] == "4242")
        #expect(env["ARIA_MCP_STATS_STORE"] == nil)
    }

    @Test func xmlEscapeHandlesSpecialCharacters() throws {
        #expect(
            LaunchAgent.xmlEscape("/Users/a&b/<c>/moot-mgr") ==
            "/Users/a&amp;b/&lt;c&gt;/moot-mgr"
        )
        // An ampersand in a path must not break plist parsing.
        let plist = LaunchAgent.makePlist(
            label: "com.mootx01.mgr",
            programArguments: ["/Users/a&b/moot-mgr", "serve"],
            stdoutPath: "/tmp/o.log",
            stderrPath: "/tmp/e.log"
        )
        _ = try PropertyListSerialization.propertyList(from: Data(plist.utf8), format: nil)
    }
}
