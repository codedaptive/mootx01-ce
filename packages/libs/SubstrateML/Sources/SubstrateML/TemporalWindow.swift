// TemporalWindow.swift
//
// Part of hierarchical temporal compression; the overview is in TemporalCompression.swift.

import Foundation
import SubstrateTypes

public struct TemporalWindow: Equatable, Sendable {
    public let startHLC: HLC
    public let endHLC: HLC
    public let level: WindowLevel
    public var fingerprint: Fingerprint256
    public var rowCount: UInt32

    public init(startHLC: HLC,
                endHLC: HLC,
                level: WindowLevel,
                fingerprint: Fingerprint256,
                rowCount: UInt32) {
        self.startHLC = startHLC
        self.endHLC = endHLC
        self.level = level
        self.fingerprint = fingerprint
        self.rowCount = rowCount
    }

    /// Empty window for a level. Identity element for OR-reduction.
    public static func empty(level: WindowLevel) -> TemporalWindow {
        return TemporalWindow(startHLC: .zero,
                              endHLC: .zero,
                              level: level,
                              fingerprint: .zero,
                              rowCount: 0)
    }
}
