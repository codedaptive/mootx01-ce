import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

extension MigrationBenchmark {
    /// Refuse a loser set that names a branch in a terminal status.
    ///
    /// The set collapses to its distinct branch ids, and the handles are walked
    /// in `uuidString` order, so the first won or merged handle in that order is
    /// the one named. Active and discarded handles pass. The check reads status
    /// only and writes nothing. Both promote forms call it before their promote,
    /// so a refusal leaves every branch unchanged.
    func refuseTerminalLosers(_ losers: [any BranchHandle]) throws {
        var seen = Set<BranchID>()
        var distinct: [any BranchHandle] = []
        for loser in losers where seen.insert(loser.branchID).inserted {
            distinct.append(loser)
        }
        distinct.sort { $0.branchID.uuidString < $1.branchID.uuidString }
        for loser in distinct {
            switch loser.status {
            case .won, .merged:
                throw RecipeError.userConfirmationRequired(
                    action: "discard branch \(branchIDText(loser.branchID)) in terminal status \(loser.status.rawValue)")
            case .active, .discarded:
                continue
            }
        }
    }

    /// Lowercase hyphenated text of a branch id, as every refusal action names it.
    ///
    /// `UUID.uuidString` is uppercase, and so is `"\(id)"`, so the action texts
    /// go through this helper instead of interpolating the id directly. The
    /// Rust port's `{id}` renders lowercase; lowercasing here keeps the two
    /// ports' messages equal.
    func branchIDText(_ id: BranchID) -> String {
        id.uuidString.lowercased()
    }
}
