// thrownError.swift
//
// Shared by the SQLite floor and encrypted-format fixture tests.

/// Runs `body` and returns the error it throws, or nil when it returns normally.
public func thrownError(_ body: () throws -> Void) -> (any Error)? {
    do {
        try body()
        return nil
    } catch {
        return error
    }
}
