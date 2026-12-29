// ContextSynthesizer.swift
//
// Reads-only synthesis of a `RecallStream.Page` into a
// `ContextDocument` suitable for foundation-model consumption. Per
// NEURONKIT_SPEC C-9, the synthesizer never
// writes to the substrate and calls no estate verbs. Pure, ephemeral.
//
// The `estate:` parameter is kept from the spec signature (C-9) so the
// boundary can grow read-only queries without forcing every caller to add an
// argument. Under C-9 the parameter is reserved and
// untouched — verb dispatch through `glk.recall` or any other verb
// is prohibited here.

import Foundation
import GeniusLocusKit
import LocusKit

/// Namespace for the synthesis function. Declared as an enum (no
/// cases) so it cannot be instantiated and so test code references
/// the function with `ContextSynthesizer.synthesize(...)`, matching
/// the spec's prose.
public enum ContextSynthesizer {

    /// Synthesize a `ContextDocument` from one `RecallStream.Page`.
    ///
    /// **C-9 invariant:** This function performs no estate write,
    /// invokes no estate verb, and accesses no substrate state
    /// beyond what is already materialised in `page.rows`. The
    /// `estate:` parameter is reserved and untouched — present to
    /// match the spec signature and to allow future read-only verb
    /// composition without a source break for callers. The compiler
    /// will warn if it is unused; the underscore-discard below
    /// records the intentional non-use so future maintainers see
    /// the invariant in code.
    public static func synthesize(
        from page: RecallStream.Page,
        estate: EstateHandle,
        maxKeyInsights: Int = 3
    ) async throws -> ContextDocument {
        _ = estate // C-9: reserved, never consulted. See header doc.
        return ContextSynthesisEngine.synthesize(
            page: page, maxKeyInsights: maxKeyInsights)
    }
}
