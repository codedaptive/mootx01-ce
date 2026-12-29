// SetupText+Resolve.swift
//
// Resolves each SetupText case to its localized text, with English defaults.

import Foundation

extension SetupText {
    /// The text in `locale` from `bundle`'s table, or the English default.
    nonisolated func resolve(
        bundle: Bundle = SetupStrings.bundle, locale: Locale = .current
    ) -> String {
        switch self {
        case .headerTitle:
            String(
                localized: "setup.header.title", defaultValue: "MOOTx01 Setup",
                bundle: bundle, locale: locale)
        case .headerSubtitle:
            String(
                localized: "setup.header.subtitle", defaultValue: "Connect your AI clients to MOOTx01",
                bundle: bundle, locale: locale)
        case .detectingProgress:
            String(
                localized: "setup.detecting.progress", defaultValue: "Scanning for AI clients…",
                bundle: bundle, locale: locale)
        case .selectingIntegration:
            String(
                localized: "setup.selecting.integration", defaultValue: "Integration",
                bundle: bundle, locale: locale)
        case .depthServer:
            String(
                localized: "setup.selecting.depth.server", defaultValue: "Server only",
                bundle: bundle, locale: locale)
        case .depthSkills:
            String(
                localized: "setup.selecting.depth.skills", defaultValue: "Skills",
                bundle: bundle, locale: locale)
        case .depthPlugin:
            String(
                localized: "setup.selecting.depth.plugin", defaultValue: "Full plugin",
                bundle: bundle, locale: locale)
        case .hintServer:
            String(
                localized: "setup.selecting.hint.server",
                defaultValue: "MCP server only — tools available to clients.",
                bundle: bundle, locale: locale)
        case .hintSkills:
            String(
                localized: "setup.selecting.hint.skills", defaultValue: "Server + the mootx01-memory skill.",
                bundle: bundle, locale: locale)
        case .hintPlugin:
            String(
                localized: "setup.selecting.hint.plugin",
                defaultValue: "Server + native plugin (skill + commands) — fullest integration.",
                bundle: bundle, locale: locale)
        case .noneDetected:
            String(
                localized: "setup.selecting.noneDetected", defaultValue: "No AI clients detected",
                bundle: bundle, locale: locale)
        case .skip:
            String(
                localized: "setup.selecting.skip", defaultValue: "Skip",
                bundle: bundle, locale: locale)
        case .connect:
            String(
                localized: "setup.selecting.connect", defaultValue: "Connect",
                bundle: bundle, locale: locale)
        case .installingProgress:
            String(
                localized: "setup.installing.progress", defaultValue: "Connecting clients…",
                bundle: bundle, locale: locale)
        case .completeTitle:
            String(
                localized: "setup.complete.title", defaultValue: "Setup Complete",
                bundle: bundle, locale: locale)
        case .completeRestart:
            String(
                localized: "setup.complete.restart",
                defaultValue: "Restart your AI clients to start using MOOTx01.",
                bundle: bundle, locale: locale)
        case .done:
            String(
                localized: "setup.complete.done", defaultValue: "Done",
                bundle: bundle, locale: locale)
        case .errorTitle:
            String(
                localized: "setup.error.title", defaultValue: "Something went wrong",
                bundle: bundle, locale: locale)
        case .close:
            String(
                localized: "setup.error.close", defaultValue: "Close",
                bundle: bundle, locale: locale)
        case .badgeInstalled:
            String(
                localized: "setup.client.installed", defaultValue: "Installed",
                bundle: bundle, locale: locale)
        case .badgeNotFound:
            String(
                localized: "setup.client.notFound", defaultValue: "Not found",
                bundle: bundle, locale: locale)
        case .badgeConnected:
            String(
                localized: "setup.client.connected", defaultValue: "Already connected",
                bundle: bundle, locale: locale)
        }
    }
}
