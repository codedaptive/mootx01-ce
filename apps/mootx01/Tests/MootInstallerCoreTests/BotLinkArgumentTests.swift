// BotLinkArgumentTests.swift
//
// MootInstallerCoreTests: botLink argument parsing (--args JSON and --key pairs).

import Foundation
import Testing

@testable import MootInstallerCore

// MARK: - Argument parsing

@Suite("BotLink — argument parsing")
struct BotLinkArgumentTests {

    @Test("--args must be a JSON object; nested structures decode")
    func argsJSONStrictness() {
        let nested = BotLink.parseArgsJSON(#"{"query":"x","filter":{"kinds":["a","b"],"limit":3}}"#)
        #expect(nested?["query"] as? String == "x")
        let filter = nested?["filter"] as? [String: Any]
        #expect((filter?["kinds"] as? [String])?.count == 2)
        #expect(filter?["limit"] as? Int == 3)

        #expect(BotLink.parseArgsJSON(#"["not","an","object"]"#) == nil)
        #expect(BotLink.parseArgsJSON(#""scalar""#) == nil)
        #expect(BotLink.parseArgsJSON("{not json") == nil)
    }

    @Test("--key value pairs decode with the query parser semantics")
    func kvParserParity() {
        let parsed = BotLink.parseKVArguments(["--query", "x", "--limit", "3", "--exact", "true", "--flag"])
        #expect(parsed["query"] as? String == "x")
        #expect(parsed["limit"] as? Int == 3)
        #expect(parsed["exact"] as? Bool == true)
        #expect(parsed["flag"] as? Bool == true)
        // Bare -- separator and positionals are skipped, not misparsed.
        let skipped = BotLink.parseKVArguments(["--", "positional", "--k", "v"])
        #expect(skipped.count == 1)
        #expect(skipped["k"] as? String == "v")
    }

    @Test("--key pairs overlay the --args base (KV wins on collision)")
    func overlayPrecedence() {
        let base = BotLink.parseArgsJSON(#"{"query":"original","limit":5}"#)!
        let kv = BotLink.parseKVArguments(["--limit", "3", "--extra", "yes"])
        let merged = BotLink.overlayArguments(base: base, overlay: kv)
        #expect(merged["query"] as? String == "original", "base keys without overlay survive")
        #expect(merged["limit"] as? Int == 3, "the --key pair must win the collision")
        #expect(merged["extra"] as? String == "yes")
    }
}
