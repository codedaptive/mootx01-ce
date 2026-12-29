// confirmationNow.swift
//
// The shared confirmation instant for the benchmark tests.

import Foundation

/// Shared fixed confirmation instant; the encode-job tests supply their own.
/// Confirmation is a separate caller operation, with its own time, not `benchmarkNow`.
let confirmationNow = Date(timeIntervalSince1970: 1_700_000_100)
