// CandidatePickCommand.swift
//
// `mootx01 candidate-pick`: read or set how the server's re-ranker picks its candidates (score, legacy).

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

struct CandidatePickCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "candidate-pick",
        abstract: "Read or set how the server's re-ranker picks its candidates (score, legacy).",
        discussion: "score takes the candidates by their retrieval score; legacy by their best rank in any lane (the round robin). Unset means score. The setting is a row of the estate's preferences table; a running server reads it at its next start (the moot_recall_candidate_pick_set tool sets a running server)."
    )

    @Argument(help: "score or legacy. Omit to print the pick in force.")
    var pick: String?

    @Option(name: .long, help: "Estate whose preferences table holds the setting: a registered name, or a pathname for a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        try await runRecallSetting(.candidatePick, value: pick, db: db)
    }
}
