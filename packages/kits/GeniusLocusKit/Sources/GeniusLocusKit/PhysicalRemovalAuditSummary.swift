// PhysicalRemovalAuditSummary.swift
//
// Narrow SPI for destructive, offline developer maintenance. This surface is
// intentionally not part of the ordinary GeniusLocusKit API: callers must opt
// in with `@_spi(EstateMaintenance) import GeniusLocusKit` and must operate on
// a quiesced copy of an estate.

import Foundation
@_spi(EstateMaintenance) import CorpusKit
import LocusKit
import PersistenceKit
import SubstrateTypes

/// Count summary returned by `recordPhysicalRemovalEvents`.
@_spi(EstateMaintenance)
public struct PhysicalRemovalAuditSummary: Sendable, Equatable {
    public let requested: Int
    public let appended: Int
    public let alreadyNonLive: Int
    public let missing: Int

    public init(requested: Int, appended: Int, alreadyNonLive: Int, missing: Int) {
        self.requested = requested
        self.appended = appended
        self.alreadyNonLive = alreadyNonLive
        self.missing = missing
    }
}
