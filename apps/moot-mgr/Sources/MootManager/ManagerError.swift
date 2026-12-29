// ManagerError.swift
//
// Errors raised by `MootManager` operations.


// MARK: - ManagerError

/// Errors raised by `MootManager` operations.
///
/// Structured enum per the project error-handling rule (no optionals-plus-logging).
public enum ManagerError: Error, Sendable, Equatable {
    /// A manager operation was called before `start()` opened the store.
    case notStarted
    /// A retention window of zero or less was supplied to `setRetention(window:)`.
    case invalidRetention
    /// `setTopologyDefaultView(_:)` was given an id that is not a known view.
    case unknownTopologyView
}
