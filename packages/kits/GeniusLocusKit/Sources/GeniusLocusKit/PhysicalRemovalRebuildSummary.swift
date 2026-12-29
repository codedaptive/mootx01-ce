// PhysicalRemovalRebuildSummary.swift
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

/// Summary of the accelerator rebuild performed by `rebuildAfterPhysicalRemoval`.
@_spi(EstateMaintenance)
public struct PhysicalRemovalRebuildSummary: Sendable, Equatable {
    public let liveDrawerCount: Int
    public let matrixLiveRowCount: Int
    public let activeChunkCount: Int
    public let rebuiltBundleRooms: Int
    public let rebuiltBundleWings: Int

    public init(
        liveDrawerCount: Int,
        matrixLiveRowCount: Int,
        activeChunkCount: Int,
        rebuiltBundleRooms: Int,
        rebuiltBundleWings: Int
    ) {
        self.liveDrawerCount = liveDrawerCount
        self.matrixLiveRowCount = matrixLiveRowCount
        self.activeChunkCount = activeChunkCount
        self.rebuiltBundleRooms = rebuiltBundleRooms
        self.rebuiltBundleWings = rebuiltBundleWings
    }
}
