// SetupText+DetectedClients.swift
//
// The detected-client count, pluralized through the bundle's stringsdict.

import Foundation

extension SetupText {
    /// Formats a positive detected-client count using the bundle's one/other plural rule.
    /// Without the stringsdict, automatic grammar agreement supplies English singular
    /// and plural forms. The view handles zero separately with `noneDetected`.
    nonisolated static func detectedClients(
        _ count: Int, bundle: Bundle = SetupStrings.bundle, locale: Locale = .current
    ) -> AttributedString {
        AttributedString(
            localized: "setup.selecting.detected",
            defaultValue: "^[\(count) client](inflect: true) detected",
            bundle: bundle, locale: locale)
    }
}
