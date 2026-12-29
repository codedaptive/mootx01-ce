// PackagerThresholds.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

/// Per-estate packager thresholds read from the `recall_tuning` manifest key.
///
/// All values default to the spec constants when absent from the manifest so
/// an estate with no `recall_tuning` key behaves as if the defaults were set.
/// The quality optimizer tunes these from the per-question register offline;
/// agents never set them by hand.
public struct PackagerThresholds: Sendable, Equatable {
    // MARK: CONFIDENT gate
    /// m1 minimum margin for CONFIDENT. Spec default: 0.25.
    public let t1: Double
    /// m2 minimum lane agreement for CONFIDENT. Spec default: 0.5.
    public let t2: Double

    // MARK: WEAK gate
    /// m1 below which WEAK is triggered regardless of other signals. Spec default: 0.05.
    public let t1Prime: Double
    /// m3 (span cosine spread) below which WEAK is triggered regardless of other
    /// signals. Spec default: 0.10.
    public let t3Prime: Double

    // MARK: Row cutoff
    /// Score-cliff ratio threshold (spec §6). Spec default: 0.20.
    public let c: Double
    /// Minimum rows to return. Spec default: 3.
    public let kMin: Int
    /// Maximum rows to return. Spec default: 20.
    public let kMax: Int

    // MARK: Defaults

    public static let `default` = PackagerThresholds()

    public init(
        t1: Double = 0.25,
        t2: Double = 0.50,
        t1Prime: Double = 0.05,
        t3Prime: Double = 0.10,
        c: Double = 0.20,
        kMin: Int = 3,
        kMax: Int = 20
    ) {
        self.t1 = t1
        self.t2 = t2
        self.t1Prime = t1Prime
        self.t3Prime = t3Prime
        self.c = c
        self.kMin = kMin
        self.kMax = kMax
    }
}
