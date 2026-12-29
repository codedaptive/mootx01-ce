import LocusKit

/// Admitted by-ID hydration rows and the sensitivity-only exclusion count.
/// There is deliberately no rejected/loaded-ID channel.
public struct GLKHydrationResult: Sendable {
    public let drawers: [Drawer]
    public let withheldBySensitivity: Int
}
