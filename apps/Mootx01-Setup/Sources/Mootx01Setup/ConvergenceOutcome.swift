// ConvergenceOutcome.swift
//
// The combined result of background convergence over every depth group.

/// The combined background result, separate from the interactive Connect run.
enum ConvergenceOutcome: Equatable, Sendable {
    case reinstalled([ConvergedClient])
    case issue([String])
    case partial(reinstalled: [ConvergedClient], issue: [String])
}
