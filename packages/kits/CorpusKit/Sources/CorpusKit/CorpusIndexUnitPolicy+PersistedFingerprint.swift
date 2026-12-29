#if CORPUSKIT_STANDALONE_PASSAGES
// CorpusIndexUnitPolicy+PersistedFingerprint.swift
//
// The persisted identity of a passage-window policy: fingerprint, window and overlap.
// Standalone-only, like `CorpusIndexConfigurationStore`, which reads it.

extension CorpusIndexUnitPolicy {
    static let passageTokenizerID = "corpus-alphanumeric-v1"
    static let passagePolicyVersion: Int64 = 1
    /// What every token-windows fingerprint starts with, whatever its format version.
    static let tokenWindowsFingerprintPrefix = "token-windows"

    /// Whether `fingerprint`, as persisted, was written by the token-windows policy.
    package static func isTokenWindowsFingerprint(_ fingerprint: String) -> Bool {
        fingerprint.hasPrefix(tokenWindowsFingerprintPrefix)
    }

    var persistedFingerprint: String {
        switch self {
        case .wholeContent:
            return "whole-content-v1"
        case .tokenWindows(let window, let overlap):
            return "\(Self.tokenWindowsFingerprintPrefix)-v1:\(Self.passageTokenizerID):\(window):\(overlap)"
        }
    }

    var persistedWindow: Int? {
        guard case .tokenWindows(let window, _) = self else { return nil }
        return window
    }

    var persistedOverlap: Int? {
        guard case .tokenWindows(_, let overlap) = self else { return nil }
        return overlap
    }
}
#endif
