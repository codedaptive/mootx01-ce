// QueryDateParse.swift
//
// The result of `parseQueryDateExpression` (QueryDateWindow.swift).

import Foundation

/// The result of parsing a query for absolute date expressions.
public enum QueryDateParse: Sendable, Equatable {
    /// No absolute date expression found.
    case none
    /// Fully-anchored windows (year known).
    case anchored([QueryDateWindow])
    /// Month-only expression: the month is known, the year is not.
    /// The recipe expands this against the estate's own year span.
    case monthOnly(month: Int, matchedText: String)
}
