// EstateClock+Registry.swift
//
// The process-wide map from an estate to its one clock.

import os
import SubstrateTypes

extension EstateClock {

    /// Every estate's clock, keyed by the raw manifest `estate_uuid` text. An
    /// entry lives as long as the process: a store, the seam and a backfill
    /// opened at different times on one estate must find the same clock.
    private static let registry = OSAllocatedUnfairLock<[String: EstateClock]>(initialState: [:])

    /// The estate's maker node id: FNV-1a 32 of the raw stored `estate_uuid`
    /// text (not the re-serialised UUID, so it is byte-identical to the Rust
    /// port's), masked to a non-negative Int32.
    static func nodeID(estateText raw: String) -> Int32 {
        Int32(bitPattern: FNV.hash32(raw) & 0x7FFF_FFFF)
    }

    /// The estate's clock, made on first use at node `nodeID(estateText:)` and
    /// state zero.
    static func shared(estateText raw: String) -> EstateClock {
        registry.withLock { clocks in
            if let clock = clocks[raw] { return clock }
            let clock = EstateClock(generator: HLCGenerator(nodeID: nodeID(estateText: raw)))
            clocks[raw] = clock
            return clock
        }
    }

    /// The estate's clock (made if absent) after it takes the injected node
    /// and advances to at least its state (`adopt(_:)`). The object is never
    /// swapped, so a store opened earlier, the seam and the backfills all
    /// stamp at the injected node.
    static func install(estateText raw: String, generator: HLCGenerator) -> EstateClock {
        let clock = shared(estateText: raw)
        clock.adopt(generator)
        return clock
    }
}
