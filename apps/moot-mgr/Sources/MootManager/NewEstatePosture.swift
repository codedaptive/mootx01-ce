// NewEstatePosture.swift
//
// The at-rest form a new SQLite admin estate takes.

import Foundation

// MARK: - New-estate posture

/// The at-rest form a new SQLite admin estate takes.
public enum NewEstatePosture: Sendable, Equatable {
    case encrypted
    case plaintext
    case off
}
