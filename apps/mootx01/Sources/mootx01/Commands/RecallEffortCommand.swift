// RecallEffortCommand.swift
//
// `mootx01 recall-effort`: read or set the server's recall effort (low, medium, high, ultra).

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

struct RecallEffortCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "recall-effort",
        abstract: "Read or set the server's recall effort (low, medium, high, ultra).",
        discussion: "The level sets how many candidates the cross-encoder re-ranker takes and scores and how deep the keyword lane reaches: low 50 / 30 and 64, medium 100 / 60 and 128, high 150 / 100 and 256, ultra 512 / 300 and 512. Unset means low. The setting is a row of the estate's preferences table; a running server reads it at its next start (the moot_recall_effort_set tool sets a running server)."
    )

    @Argument(help: "low, medium, high or ultra. Omit to print the level in force.")
    var level: String?

    @Option(name: .long, help: "Estate whose preferences table holds the setting: a registered name, or a pathname for a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        try await runRecallSetting(.effort, value: level, db: db)
    }
}
