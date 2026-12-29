// SetupPhase.swift
//
// The phases of the setup assistant, which SetupView switches on.

/// The phases the setup assistant walks through.
enum SetupPhase: Equatable {
    case detecting
    case selecting
    case installing
    case complete
    case error(String)
}
