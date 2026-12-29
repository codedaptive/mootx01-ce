// DbRefusal.swift
//
// The one-line refusal `db create`, `register`, `unregister`, `open` and `delete` throw.

/// Why a `db` subcommand refused the requested operation, as one line.
/// ArgumentParser prints it after "Error: " and exits 1; unlike
/// `ValidationError`, it adds no usage text.
struct DbRefusal: Error, Equatable, CustomStringConvertible {
    /// The whole operational refusal message for the `db` subcommand.
    let reason: String
    /// A refusal carrying `reason` as its message.
    init(_ reason: String) { self.reason = reason }
    /// The message, verbatim.
    var description: String { reason }
}
