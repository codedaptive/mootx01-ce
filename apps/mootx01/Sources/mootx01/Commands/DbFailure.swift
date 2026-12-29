// DbFailure.swift
//
// The one-line failure `db create` and `db delete` throw.

/// Why a `db` subcommand failed while preparing an estate, cleaning up, writing
/// a warning, removing files or disposing of a key, as one line. ArgumentParser
/// prints it after "Error: " and exits 1; unlike `ValidationError`, it adds no usage text.
struct DbFailure: Error, Equatable, CustomStringConvertible {
    /// The whole operational failure message, including any cleanup failure.
    let reason: String
    /// A failure carrying `reason` as its message.
    init(_ reason: String) { self.reason = reason }
    /// The message, verbatim.
    var description: String { reason }
}
