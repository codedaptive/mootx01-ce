// Cases+CustomTestStringConvertible.swift
//
// Names each shared composed-recall case in the test report.

import Testing

/// A shared case is named by its fixture name in the test report.
extension Cases.Case: CustomTestStringConvertible {
    var testDescription: String { name }
}
