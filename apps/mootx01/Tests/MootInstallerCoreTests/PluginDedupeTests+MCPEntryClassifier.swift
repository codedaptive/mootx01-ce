// PluginDedupeTests+MCPEntryClassifier.swift
//
// MootInstallerCoreTests: PluginDedupeTests' MCPEntryClassifier.classify tests,
// including the positive shape check.

import Testing
import Foundation
@testable import MootInstallerCore

extension PluginDedupeTests {

    // MARK: - MCPEntryClassifier

    @Test("an HTTP entry (no env) classifies as oursDefault")
    func classifyHTTPEntryIsOursDefault() {
        let entry: [String: Any] = ["type": "http", "url": "http://127.0.0.1:4242"]
        #expect(MCPEntryClassifier.classify(entry: entry) == .oursDefault)
    }

    @Test("a proxy/stdio entry with no env override classifies as oursDefault")
    func classifyPlainCommandEntryIsOursDefault() {
        let entry: [String: Any] = ["command": "/usr/local/bin/mootx01", "args": ["proxy"], "env": [String: Any]()]
        #expect(MCPEntryClassifier.classify(entry: entry) == .oursDefault)
    }

    @Test("an env block never selects an estate, so it never makes our entry foreign")
    func classifyEnvBlockDoesNotMarkForeign() {
        let entry: [String: Any] = [
            "command": "/usr/local/bin/mootx01", "args": ["proxy"],
            "env": ["MOOTX01_HTTP_PORT": "4242", "SOME_UNRELATED_KEY": "/Users/dev/rig-a"],
        ]
        #expect(MCPEntryClassifier.classify(entry: entry) == .oursDefault)
    }

    // MARK: - Positive shape check

    @Test("a malformed empty entry never classifies as oursDefault")
    func classifyMalformedEmptyEntryIsForeign() {
        let entry: [String: Any] = [:]
        guard case .foreign = MCPEntryClassifier.classify(entry: entry) else {
            Issue.record("expected .foreign for a malformed {} entry — must never be auto-removed")
            return
        }
    }

    @Test("a foreign command under our key name never classifies as oursDefault")
    func classifyForeignCommandUnderOurKeyIsForeign() {
        // Structurally valid, no env override at all — but the command does
        // not resolve to mootx01, so it must not classify as .oursDefault on env
        // absence alone.
        let entry: [String: Any] = ["command": "/usr/bin/some-other-server", "args": ["--stdio"]]
        guard case .foreign = MCPEntryClassifier.classify(entry: entry) else {
            Issue.record("expected .foreign for a foreign command entry under our key")
            return
        }
    }

    @Test("a mootx01 command entry without serve/proxy args never classifies as oursDefault")
    func classifyMootx01CommandWithoutRecognizedArgsIsForeign() {
        // Basename matches, but args don't match either recognized shape —
        // shouldn't happen for our own writes, so treat conservatively.
        let entry: [String: Any] = ["command": "/usr/local/bin/mootx01", "args": ["--version"]]
        guard case .foreign = MCPEntryClassifier.classify(entry: entry) else {
            Issue.record("expected .foreign for an unrecognized args shape")
            return
        }
    }

    @Test("a loopback URL on a non-default port never classifies as oursDefault")
    func classifyLoopbackURLNonstandardPortIsForeign() {
        // Structurally a loopback HTTP entry, but not on the exact port this
        // installer writes — may be a different, deliberately-scoped daemon
        // instance. Env absence must not classify it as .oursDefault (HTTP entries
        // carry no env at all).
        let entry: [String: Any] = ["type": "http", "url": "http://127.0.0.1:9999"]
        guard case let .foreign(reason) = MCPEntryClassifier.classify(entry: entry) else {
            Issue.record("expected .foreign for a nonstandard-port loopback URL")
            return
        }
        #expect(!reason.isEmpty)
    }

    @Test("a non-loopback URL never classifies as oursDefault")
    func classifyNonLoopbackURLIsForeign() {
        let entry: [String: Any] = ["type": "http", "url": "http://example.com:4242"]
        guard case .foreign = MCPEntryClassifier.classify(entry: entry) else {
            Issue.record("expected .foreign for a non-loopback host")
            return
        }
    }

    @Test("the localhost loopback shape also classifies as oursDefault")
    func classifyLocalhostLoopbackIsOursDefault() {
        let entry: [String: Any] = ["url": "http://localhost:4242"]
        #expect(MCPEntryClassifier.classify(entry: entry) == .oursDefault)
    }

    @Test("a legacy bare serve command entry still classifies as oursDefault")
    func classifyLegacyServeCommandIsOursDefault() {
        let entry: [String: Any] = ["command": "/usr/local/bin/mootx01", "args": ["serve"], "env": [String: Any]()]
        #expect(MCPEntryClassifier.classify(entry: entry) == .oursDefault)
    }
}
