// HLCError.swift

import Foundation

/// Errors thrown by HLC wire decoding and clock advance.
public enum HLCError: Error, Sendable, Equatable {
    /// Wire buffer was not exactly 16 bytes.
    case invalidWireLength(Int)
    /// The stamp has no representable successor: physical Int64.max with
    /// logical Int32.max. Thrown by `HLC.advanced()`, `HLCGenerator.send`
    /// and `HLCGenerator.receive`; no stamp is emitted and the generator
    /// state is unchanged.
    case counterExhausted
}
