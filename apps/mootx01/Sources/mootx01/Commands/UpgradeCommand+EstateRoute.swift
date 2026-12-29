// UpgradeCommand+EstateRoute.swift
//
// The three estate routes of `mootx01 upgrade` and the step order each runs.

import Foundation

extension UpgradeCommand {
    enum EstateRoute: CaseIterable, Equatable {
        case estateOnly, alreadyCurrent, converge

        var order: [EstateStep] {
            switch self {
            case .estateOnly: return UpgradeCommand.estateOnlyOrder
            case .alreadyCurrent: return UpgradeCommand.alreadyCurrentOrder
            case .converge: return UpgradeCommand.convergeOrder
            }
        }
    }
}
