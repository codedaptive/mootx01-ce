// branchSetupNow.swift
//
// The instant the benchmark tests use for their own branch setup.

import Foundation

/// Fixed instant for the test's own branch derivations and captures,
/// distinct from the confirmation instant.
package let branchSetupNow = Date(timeIntervalSince1970: 1_700_000_050)
