// WaitingEstates.swift
//
// The registered estates the preference table migration waited for, and the
// error its removal hook caught.

import Foundation

/// The registered estates the preference table migration waited for, kept
/// by the step's removal check so the step can name them.
actor WaitingEstates {
    private(set) var names: [String] = []
    /// The error the other-estate import threw inside the preference step's
    /// removal hook, rethrown by the step once the owner returns.
    private(set) var failure: (any Error)?
    func record(_ names: [String]) { self.names = names }
    func fail(_ error: any Error) { failure = error }
}
