#if CORPUSKIT_STANDALONE_PASSAGES
// CorpusIndexUnitPolicyFingerprintTests.swift
//
// Reading the policy kind back from a persisted fingerprint.

import Testing
@testable import CorpusKit

@Suite("CorpusIndexUnitPolicy fingerprint")
struct CorpusIndexUnitPolicyFingerprintTests {
    @Test("isTokenWindowsFingerprint reads the policy kind", arguments: [
        ("token-windows-v1:corpus-alphanumeric-v1:512:64", true),
        (CorpusIndexUnitPolicy.tokenWindows(windowTokens: 256, overlapTokens: 32).persistedFingerprint, true),
        ("whole-content-v1", false),
        ("whole-content-v1:token-windows", false),
        ("", false),
    ])
    func isTokenWindowsFingerprintReadsThePolicyKind(fingerprint: String, expected: Bool) {
        #expect(CorpusIndexUnitPolicy.isTokenWindowsFingerprint(fingerprint) == expected)
    }
}
#endif
