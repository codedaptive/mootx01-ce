// StatusCommand.swift
//
// Show current serve state with the OBSERVED vocabulary:
// registration, PID, and port answers are reported as the observations they
// are — never equated with a running/ready server. Also shows the active
// estate name, recorded mounts, wired MCP clients, and a brief estate summary: the file size as
// a proxy for content, and the estate's fact confidence floor.

import ArgumentParser
import FactExtractionKit
import Foundation
import GeniusLocusKit
import MootFactExtractorActivation
import MootInstallerCore

struct StatusCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "status",
        abstract: "Show server state, active estate, and wired clients."
    )
}
