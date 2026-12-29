// Double+Ln2.swift
//
// Part of matrix decay; the overview is in MatrixDecay.swift.

import Foundation
import SubstrateTypes
import IntellectusLib

extension Double {
    /// ln(2) constant for half-life math. Defined here to avoid
    /// pulling Darwin's M_LN2 macro.
    public static let ln2: Double = 0.6931471805599453
}
