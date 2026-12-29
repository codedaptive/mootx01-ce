// AuditGate.swift
//
// The single write gate. The vocabulary validator that arms it is
// `VocabularyValidator` (Vocabulary.swift).
// Every mutation to a row's bitmaps goes through `AuditGate.admit`. A
// consumer supplies the row identity and only the field values IT owns;
// the gate read-modify-writes those into the prior snapshot (preserving
// every bit not addressed), enforces the admitted vocabulary
// (basis ∪ the instance's frozen union — field existence AND legal
// value AND width), validates the result against the basis invariants
// (RowStateAutomaton: legal transition + I-22 forbidden combinations),
// assigns a deterministic content-ID, and emits one canonical snapshot
// AuditEvent.
//
// Corruption is unrepresentable through this interface. A write either
// lands in a declared field, with an in-range value that fits the
// field width, producing a legal transition and a legal combination,
// or it is refused. The vocabulary itself is validated once, at
// instantiation, by `VocabularyValidator.freeze` — overlapping slots,
// basis collisions, and malformed widths are rejected before any data
// exists, so a database can never run on a corrupt vocabulary. The two
// together — write gate and vocabulary freeze — are what make the
// guarantee total; either alone leaves a hole.
//
// Scope of the guarantee: structural integrity, not intent. The gate
// makes an illegal state impossible (out-of-range value, undeclared
// field, illegal transition, corrupt vocabulary). It does not prevent
// a wrong-but-legal value; that is a correct recording of a mistaken
// intent, and the audit log is what makes it recoverable.
//
// Purity: pure functions, no I/O. The gate and the validator perform no
// storage access and keep no state between calls. The caller sequences the
// open (reads the header, freezes the vocabulary, arms the gate, drains the
// write queue); nothing in this package enforces that order. Package dependencies are
// listed in Package.swift; this file imports SubstrateTypes.
//
// Governed by I-7 and I-11. Each port pins one content-ID vector in its tests;
// the ports share no vector files.
//
// The four internal adjective enums stay in this file: the Guardian scans
// this path for their @guardian-pair sentinels
// (tools/guardian/Sources/guardian/main.swift:67-68).

import SubstrateTypes

// MARK: - SubstrateLib adjective vocabulary enums
//
// SubstrateLib-local enum types for the four adjective-axis fields.
// Vocabulary.basis derives its legalValues from these enums at compile
// time, so adding a case automatically extends the gate vocabulary
// without a manual integer-array update.
//
// Raw values are identical to the LocusKit counterparts in
// LocusKit/Adjectives.swift (State, AdjectiveSensitivity,
// AdjectiveExportability, Trust). The layer below LocusKit cannot
// import those types (dependency graph points the other way), so
// SubstrateLib maintains its own copies. GuardianPairParityTests
// (LocusKit/Tests) enforces cross-layer parity at CI time.

// @guardian-pair: state-basis AuditState.allCases <-> State.allCases (raw set equality)
enum AuditState: Int, CaseIterable {
    case active = 0, pending = 1, contested = 2, accepted = 3
    case superseded = 16, decayed = 17, withdrawn = 18, expired = 19
    case rejected = 32, tombstoned = 33
}

// @guardian-pair: sensitivity-basis AuditSensitivity.allCases <-> AdjectiveSensitivity.allCases (raw set equality)
enum AuditSensitivity: Int, CaseIterable {
    case normal = 0, elevated = 16, restricted = 32, secret = 48
}

// @guardian-pair: exportability-basis AuditExportability.allCases <-> AdjectiveExportability.allCases (raw set equality)
enum AuditExportability: Int, CaseIterable {
    case private_ = 0, public_ = 32
}

// @guardian-pair: trust-basis AuditTrust.allCases <-> Trust.allCases (raw set equality)
enum AuditTrust: Int, CaseIterable {
    case verbatim = 0, observed = 1, imported = 2, canonical = 3
    case derived = 4, proposed = 5, ambient = 6
}

// MARK: - The gate

public enum AuditGate {

    /// The event names a verb may record besides its own token, closed and
    /// owned by the gate. The gate checks the transition by verb and the
    /// event stores the name, and readers key on the name (LocusKit's floor
    /// repair, GeniusLocusKit's AuditBridge), so a name is an alias tied to
    /// the verb the gate checked, never free text: a plain mutate cannot be
    /// recorded as a demotion, an expunge or a grant. Registered:
    /// `contest` → `contestFromSourceRegrade`, LocusKit's source re-grade
    /// demotion; `mutate` → `regradeFromSource`, its re-grade through the gate
    /// (a mutate self-loop keeping its stored name). Adding a name changes
    /// SUBSTRATELIB_SPEC § 5.3 in both ports.
    public static let recordedEventNames: [RowVerb: Set<String>] = [
        .contest: ["contestFromSourceRegrade"],
        .mutate: ["regradeFromSource"],
    ]
}
