// UpgradeCommand+EstateStepCause.swift
//
// Why an estate step failed: the owner's thrown error or a typed refusal.

import Foundation

extension UpgradeCommand {
    // Not Equatable: the owner's Error existential is retained for downcasts,
    // not compared or flattened into diagnostic text.
    enum EstateStepCause: Sendable {
        case thrown(any Error)
        case refused(StepRefusal)
    }
}
