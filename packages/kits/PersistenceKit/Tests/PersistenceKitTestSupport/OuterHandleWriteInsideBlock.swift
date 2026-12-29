// OuterHandleWriteInsideBlock.swift

/// The error a refused outer-handle write throws.
public struct OuterHandleWriteInsideBlock: Error, Sendable, Equatable {
    /// The table or blob key the refused write addressed.
    public let target: String
}
