// PackagerAnswerMode.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

/// The `answer` adjective on `moot_memory_search`.
///
/// Mirrors the three values in the MCP schema. `never` is the default and
/// returns dense rows only.
public enum PackagerAnswerMode: String, Sendable {
    /// Dense rows only — no answer block. This is the default and ships on
    /// every new `GLKPackagedResult` unless the caller explicitly passes
    /// `.always` or `.auto`.
    case never
    /// Always compose and prepend the answer block plus rows (L1-full).
    case always
    /// Server picks the response level by the confidence gate (§4).
    /// CONFIDENT → L0, INTERMEDIATE → L1-full, WEAK → rowsOnly.
    case auto
}
