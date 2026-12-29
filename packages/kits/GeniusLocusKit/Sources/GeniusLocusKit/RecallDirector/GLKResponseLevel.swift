// GLKResponseLevel.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

/// Which response shape the packager selected.
public enum GLKResponseLevel: Sendable, Equatable {
    /// Answer only: answer block (text + citations + confidence), no rows.
    case l0AnswerOnly
    /// Answer + dense pile: answer block followed by rows.
    case l1Full
    /// Rows only: no answer block (WEAK gate or answer:never).
    case rowsOnly
}
