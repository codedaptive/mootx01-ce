// ConvergenceRun.swift
//
// The result of one depth group's background install subprocess.

/// The failure lines, if any, from one depth group's install subprocess.
struct ConvergenceRun: Equatable, Sendable {
    let group: ConvergenceGroup
    let failed: [String]
}
