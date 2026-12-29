// SpanEncoderThreads.swift
//
// The span encoder's `MOOTX01_ENCODE_THREADS` setting, read for provenance.

import Foundation

/// The span encoder's thread setting, read for provenance on Apple platforms.
public enum SpanEncoderThreads {
    /// The environment key both ports read.
    public static let environmentKey = "MOOTX01_ENCODE_THREADS"

    /// The configured value: a positive integer, or nil when the key is
    /// absent, empty or malformed. Never applied on Apple platforms.
    public static func configured(environment: [String: String]) -> Int? {
        guard let raw = environment[environmentKey]?.trimmingCharacters(in: .whitespaces),
              !raw.isEmpty, let value = Int(raw), value > 0 else { return nil }
        return value
    }
}
