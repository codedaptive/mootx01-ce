// UninstallOutcome.swift
//
// The outcome of `Installer.uninstall`.

import Foundation

/// Outcome of `Installer.uninstall`. JSON clients (plugin-owned MCP connections) are
/// ownership-aware: `.removed` is returned only for an `.oursDefault` entry. Non-JSON
/// formats (Continue, TOML, Hermes YAML) have no entry check and no ownership check:
/// they return `.removed` whenever their config file exists, and they remove the
/// server without classifying it. See the doc comment on `uninstall(...)`.
public enum UninstallOutcome: Equatable, Sendable {
    /// Nothing was taken out. A missing config file gives this for every format. For
    /// JSON it also covers a file that does not parse and a config with no entry under
    /// the server name. A config file in any other format is left alone and also
    /// reports this.
    case notPresent
    /// JSON: the entry was taken out, only when it is `.oursDefault`.
    /// Continue, TOML and Hermes YAML: whenever their config file exists, with no entry
    /// check.
    case removed
    /// A JSON entry existed but classified `.foreign` — left
    /// untouched. Carries the reason and the config path for reporting.
    case retainedForeign(reason: String, path: String)
}
