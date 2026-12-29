// DecayingMatrix.swift
//
// Part of matrix decay; the overview is in MatrixDecay.swift.

import Foundation
import SubstrateTypes
import IntellectusLib

/// A square or rectangular floating-point matrix, stored as a flat
/// row-major `[Double]`.
public struct DecayingMatrix: Sendable {
    public let rows: Int
    public let cols: Int
    public var values: [Double]
    /// Half-life in seconds.
    public let halfLifeSeconds: Double
    /// HLC physical_time (in seconds) of the last decay step.
    public var lastDecayTimeSeconds: Int64

    public init(rows: Int, cols: Int,
                halfLifeSeconds: Double,
                lastDecayTimeSeconds: Int64 = 0) {
        precondition(rows > 0 && cols > 0, "matrix dimensions must be positive")
        precondition(halfLifeSeconds > 0, "half-life must be positive")
        self.rows = rows
        self.cols = cols
        self.values = [Double](repeating: 0, count: rows * cols)
        self.halfLifeSeconds = halfLifeSeconds
        self.lastDecayTimeSeconds = lastDecayTimeSeconds
    }

    public subscript(row: Int, col: Int) -> Double {
        get { return values[row * cols + col] }
        set { values[row * cols + col] = newValue }
    }
}
