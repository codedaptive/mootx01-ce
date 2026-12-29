// LikeToken.swift

import Foundation

/// One element of a LIKE pattern once its escapes are applied. Shared by the
/// InMemory matcher and the PostgreSQL pattern rewrite so both read a pattern
/// the same way.
package enum LikeToken: Equatable, Sendable {
    /// `%`: any run of zero or more scalars.
    case anyRun
    /// `_`: exactly one scalar.
    case anyOne
    /// A scalar that must be present, compared by `LikeMatcher.fold`.
    case literal(Unicode.Scalar)
}
