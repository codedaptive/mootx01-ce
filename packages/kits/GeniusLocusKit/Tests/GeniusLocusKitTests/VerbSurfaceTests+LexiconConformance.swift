// VerbSurfaceTests+LexiconConformance.swift
// VerbSurfaceTests: AriaLexiconLib §7.2 acceptance-matrix conformance (suite declared in VerbSurfaceTests.swift).

import Testing
import Foundation
import AriaLexiconLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension VerbSurfaceTests {
    // MARK: - AriaLexiconLib §7.2 acceptance-matrix conformance

    /// Every `(Verb, Noun)` pair the GLK surface routes is accepted
    /// by the AriaLexiconLib §7.2 matrix. If this asserts false the
    /// surface has drifted from the matrix and must be reconciled
    /// before merge.
    @Test
    func surfaceTargetsAreAcceptedByLexicon() {
        #expect(
            AriaLexiconConformance.everySurfaceTargetIsAccepted(),
            "GLK surface targets must satisfy AriaLexiconLib §7.2"
        )
    }

    /// The lexicon's enumeration of legal pairs is non-empty and
    /// every entry is accepted by the matrix lookup. Tautological
    /// for `legalPairs` itself; here as a guard against future
    /// refactors that change the enumeration without updating the
    /// underlying lookup.
    @Test
    func enumeratedLegalPairsAreAccepted() {
        let pairs = AriaLexiconConformance.legalPairs
        #expect(!pairs.isEmpty, "legalPairs must enumerate at least one combination")
        for (noun, verb) in pairs {
            #expect(
                Acceptance.accepts(noun, verb),
                "enumerated legal pair (\(noun), \(verb)) should be accepted"
            )
        }
    }

    /// The lexicon's enumeration of illegal pairs covers everything
    /// the matrix lookup rejects. The Vector noun's row alone
    /// guarantees a non-empty set (vectors are substrate-managed and
    /// accept no verbs), which the test asserts explicitly.
    @Test
    func enumeratedIllegalPairsAreRejected() {
        let pairs = AriaLexiconConformance.illegalPairs
        #expect(!pairs.isEmpty, "illegalPairs must enumerate at least one combination (Vector accepts none)")
        for (noun, verb) in pairs {
            #expect(
                !Acceptance.accepts(noun, verb),
                "enumerated illegal pair (\(noun), \(verb)) should be rejected"
            )
        }
        // Vector accepts no verbs — every verb against Vector is illegal.
        let vectorIllegal = pairs.filter { $0.0 == .vector }
        #expect(vectorIllegal.count == Verb.allCases.count,
                "Vector should reject all nine verbs")
    }

    /// Every GLK method name resolves to a `Verb` case through the
    /// identity-by-name mapping. A failure here means a method on
    /// the GLK surface was renamed without updating the lexicon
    /// (or vice versa) — the conformance contract requires they
    /// stay in lock-step.
    @Test
    func glkMethodNamesMapToLexiconVerbs() {
        let glkMethodNames = [
            "capture", "recall", "mutate", "withdraw", "expunge",
            "reanchor", "learn", "propose", "associate",
        ]
        for name in glkMethodNames {
            #expect(
                AriaLexiconConformance.verb(for: name) != nil,
                "GLK method '\(name)' must map to an AriaLexiconLib Verb"
            )
        }
        #expect(glkMethodNames.count == Verb.allCases.count,
                "GLK surface must cover all nine lexicon verbs")
    }
}
