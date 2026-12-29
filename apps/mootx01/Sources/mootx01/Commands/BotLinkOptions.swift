// BotLinkOptions.swift
//
// The options every botlink subcommand shares.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

/// Shared options for every botlink subcommand.
struct BotLinkOptions: ParsableArguments {
    @Option(name: .long, help: "Resident daemon base URL override (dev only; loopback required).")
    var http: String?

    @Option(name: .long, help: "Named estate; forces the serve-subprocess path.")
    var db: String?
}
