// ConvergenceGroup.swift
//
// One depth group of already-wired clients for background convergence.

import MootInstallerCore

/// Already-wired clients that can share one install subprocess at the same depth.
struct ConvergenceGroup: Equatable, Sendable {
    let depth: InstallDepth
    let clientIDs: [String]
    let displayNames: [String]
}
