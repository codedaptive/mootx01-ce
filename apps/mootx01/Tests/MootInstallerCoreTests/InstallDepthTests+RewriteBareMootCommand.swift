// InstallDepthTests+RewriteBareMootCommand.swift
//
// DepthInstaller.rewriteBareMootCommand on both JSON spellings.
// Part of the InstallDepthTests suite (described in InstallDepthTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallDepthTests {

    /// Direct unit coverage of `rewriteBareMootCommand`. This rewrite is
    /// currently dead for every host reachable through `installPlugin`, since
    /// every manifest-bundle host packages an HTTP-shaped entry, but the
    /// mechanism must still behave correctly if a host falls back to the
    /// proxy-bridge `command` shape. Mirrors
    /// the `injectVaultEnvShapeCheck` standard: exercise both string forms
    /// `JSONSerialization.data(withJSONObject:options: .prettyPrinted)`
    /// actually produces (`"command" : "mootx01"` on the space-before-colon
    /// form the embedded packages use, and `"command": "mootx01"` as the
    /// second pattern the function also matches), verify the bare
    /// placeholder becomes the absolute binary path, verify forward slashes
    /// in that path are NOT escaped as `\/` (`jsonEscapedString`'s
    /// `.withoutEscapingSlashes` contract), and verify a `command` value
    /// that is not the bare `"mootx01"` placeholder is left untouched.
    @Test("rewriteBareMootCommand replaces the bare mootx01 command placeholder with the absolute binary path")
    func rewriteBareMootCommandFixture() {
        let binaryPath = "/usr/local/bin/mootx01"

        let spaceColonSpace = #"{"mcpServers":{"mootx01":{"command" : "mootx01","args":["proxy"]}}}"#
        let rewrittenA = DepthInstaller.rewriteBareMootCommand(in: spaceColonSpace, binaryPath: binaryPath)
        #expect(rewrittenA.contains("\"command\" : \"\(binaryPath)\""),
                "space-before-colon form must be rewritten to the absolute path; got: \(rewrittenA)")
        #expect(!rewrittenA.contains("\"command\" : \"mootx01\""),
                "the bare placeholder must not survive the rewrite")

        let colonSpace = #"{"command": "mootx01"}"#
        let rewrittenB = DepthInstaller.rewriteBareMootCommand(in: colonSpace, binaryPath: binaryPath)
        #expect(rewrittenB == #"{"command": "/usr/local/bin/mootx01"}"#,
                "colon-space form must be rewritten to the absolute path; got: \(rewrittenB)")
        #expect(!rewrittenB.contains("/usr/local/bin/mootx01".replacingOccurrences(of: "/", with: "\\/")),
                "forward slashes in the placed binary path must not be escaped as \\/")

        // A command value that is not the bare "mootx01" placeholder (e.g.
        // already-absolute, or a different binary entirely) must be left
        // exactly as-is — this rewrite only ever targets the placeholder.
        let alreadyAbsolute = #"{"command": "/opt/other/tool"}"#
        #expect(DepthInstaller.rewriteBareMootCommand(in: alreadyAbsolute, binaryPath: binaryPath) == alreadyAbsolute,
                "a non-placeholder command value must be untouched")
    }
}
