// DreamingSubstrateReader+Defaults.swift
//
// The default `dreamedActiveTunnels` of `DreamingSubstrateReader` (DreamingSubstrateReader.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

// MARK: - Protocol default implementations for test-fake compatibility

/// Default implementations so that existing test fakes
/// continue to compile without modification. Production adapters
/// (`EstateDreamingReader`, `EstateDreamingSink`) provide real implementations.
public extension DreamingSubstrateReader {
    /// Default: return empty — fakes that do not set up dreamed tunnels get
    /// a no-op OMEGA sweep (nothing to retire). Override in production adapter.
    func dreamedActiveTunnels() async throws -> [Tunnel] { [] }
}
