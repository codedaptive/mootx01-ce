import Foundation

public struct DerivationReceiverReport: Sendable {
    public var scanned = 0
    public var accepted = 0
    public var waiting = 0
    public var stale = 0
    public var refused = 0
    public var invalid = 0
    public var retained = 0
    /// Work keys whose accepted result was gone and which now accept a
    /// surviving result again.
    public var restored = 0
}
