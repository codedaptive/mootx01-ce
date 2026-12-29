import Foundation

public struct ReplayWindow: Sendable, Equatable {

    public private(set) var highestSeen: UInt64 = 0

    public private(set) var bitmap: UInt128 = 0

    public var isExhausted: Bool { highestSeen == UInt64.max }

    public init() {}

    public mutating func admit(_ sequence: UInt64) -> Bool {
        guard sequence != 0 else { return false }

        if sequence > highestSeen {
            let delta = sequence - highestSeen
            if delta >= FirstPartyAuthProtocol.replayWindowWidth {
                bitmap = 0
            } else {
                bitmap <<= UInt128(delta)
            }
            bitmap |= 1
            highestSeen = sequence
            return true
        }

        let delta = highestSeen - sequence
        guard delta < FirstPartyAuthProtocol.replayWindowWidth else { return false }
        let mask = UInt128(1) << UInt128(delta)
        guard bitmap & mask == 0 else { return false }
        bitmap |= mask
        return true
    }
}
