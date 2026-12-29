// CommunityFirstRunDatabaseNotNew.swift
//
// Refusal of a first open whose database was filled in between the host's read and GeniusLocusKit's new-database token.

import Foundation

/// Refusal of a first open whose database was absent when the host read it but
/// was not empty when GeniusLocusKit's classifier minted the new-database
/// token: it was filled in between, so it is never created over. A struct of
/// its own rather than a `CommunityDaemonError` case, because its description is
/// the serve's text byte for byte (`ServeCommand.FirstRunDatabaseNotNew`), and a
/// description on that enum would change how every other case prints.
public struct CommunityFirstRunDatabaseNotNew: Error, Sendable, Equatable, CustomStringConvertible {
    /// The database path.
    public let database: String

    public var description: String {
        "cannot create estate at \(database.debugDescription): the database is no longer empty; nothing was created"
    }
}
