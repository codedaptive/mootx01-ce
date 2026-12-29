// Fingerprint256Error.swift

import Foundation

/// Errors from decoding a `Fingerprint256` from external bytes.
public enum Fingerprint256Error: Error, Sendable {
    /// The byte array was not 32 bytes; carries the length received.
    case invalidWireLength(Int)
}
