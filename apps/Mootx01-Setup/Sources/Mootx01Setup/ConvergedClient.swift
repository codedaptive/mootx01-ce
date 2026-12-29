// ConvergedClient.swift
//
// One client background convergence reinstalled, with its depth.

import MootInstallerCore

/// A client successfully reinstalled at its detected integration depth.
struct ConvergedClient: Equatable, Sendable {
    let displayName: String
    let depth: InstallDepth
}
