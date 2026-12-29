// RowKeyDerivation+IdSpellings.swift
//
// The spellings under which one id's text may be stored (SPEC D-5).

import Foundation

extension RowKeyDerivation {

    /// The texts a lookup by id accepts, in priority order: the text as given,
    /// then, when `uuid(fromText:)` reads it as a UUID, its uppercase and
    /// lowercase forms, without repeats. Any other text gives `[text]`.
    /// Why: the Swift port writes UUID text in uppercase and the Rust port in
    /// lowercase, so one id can be stored in either case.
    public static func idSpellings(fromText text: String) -> [String] {
        guard let uuid = uuid(fromText: text) else { return [text] }
        let upper = uuid.uuidString
        var spellings = [text]
        for spelling in [upper, upper.lowercased()] where !spellings.contains(spelling) {
            spellings.append(spelling)
        }
        return spellings
    }
}
