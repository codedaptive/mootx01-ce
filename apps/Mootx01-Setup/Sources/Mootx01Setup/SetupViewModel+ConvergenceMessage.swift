// SetupViewModel+ConvergenceMessage.swift
//
// SetupViewModel's localized window lines for a ConvergenceOutcome.

import Foundation

extension SetupViewModel {
    /// Renders the localized success summary and hint for successful groups,
    /// followed by the issue header and verbatim failure lines for failed groups.
    /// Partial outcomes include both; the injected locale also controls the list.
    nonisolated static func convergenceMessageLines(
        for outcome: ConvergenceOutcome, bundle: Bundle, locale: Locale
    ) -> [String] {
        switch outcome {
        case .reinstalled(let clients):
            let entries = clients.map { client in
                let depthName: String
                switch client.depth {
                case .plugin:
                    depthName = String(
                        localized: "setup.convergence.depth.plugin", defaultValue: "plugin",
                        bundle: bundle, locale: locale)
                case .server:
                    depthName = String(
                        localized: "setup.convergence.depth.server", defaultValue: "server",
                        bundle: bundle, locale: locale)
                case .skills:
                    depthName = String(
                        localized: "setup.convergence.depth.skills", defaultValue: "skills",
                        bundle: bundle, locale: locale)
                }
                let format = String(
                    localized: "setup.convergence.client", defaultValue: "%1$@ (%2$@)",
                    bundle: bundle, locale: locale)
                return String(format: format, locale: locale, client.displayName, depthName)
            }
            let formatter = ListFormatter()
            formatter.locale = locale
            let list = formatter.string(from: entries) ?? ""
            let summary = String(
                localized: "setup.convergence.reinstalled",
                defaultValue: "reinstalled match existing settings: %@",
                bundle: bundle, locale: locale)
            return [
                String(format: summary, locale: locale, list),
                String(
                    localized: "setup.convergence.hint",
                    defaultValue: "run mootx01 install to change settings level",
                    bundle: bundle, locale: locale),
            ]
        case .issue(let lines):
            return [String(
                localized: "setup.convergence.issue",
                defaultValue: "Could not reinstall existing connections:",
                bundle: bundle, locale: locale)] + lines
        case .partial(let clients, let lines):
            return convergenceMessageLines(for: .reinstalled(clients), bundle: bundle, locale: locale)
                + convergenceMessageLines(for: .issue(lines), bundle: bundle, locale: locale)
        }
    }
}
