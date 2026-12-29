// ManagerLaneOutcome.swift
//
// The outcome of one manager-lane action (S-527).

enum ManagerLaneOutcome: Equatable, Sendable {
    case connected
    case needsPassword
    case failed(ManagerLaneError)
}
