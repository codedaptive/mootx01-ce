// SubstrateErrorText.swift
//
// The text each `SubstrateError` case renders to.
//
// These are developer-facing error descriptions, not UI text: the
// localization rule does not apply, and they stay ASCII literals.
//
// They mirror the Rust `impl Display for SubstrateError` (rust/src/verbs/substrate_error/substrate_error_display.rs)
// byte for byte, so one error reads the same in both ports. Two renderings
// follow from Rust's derived `Debug`, which the Rust Display impl formats
// into the message:
//   - a RowState prints as its PascalCase case name (Active, Pending, ...),
//     not as RowState.description, which is lowercase and is relied on by
//     RowStateError text elsewhere;
//   - a RowId prints as "RowId(<n>)", where <n> is the decimal of the id's
//     128 bits read big-endian as an unsigned integer. Rust's RowId is
//     `RowId(pub u128)`, and allocRowId / alloc_row_id build the same 128
//     bits big-endian, so a Swift UUID and a Rust RowId holding the same row
//     print the same digits.
// `counterExhausted` carries an HLCError, whose text mirrors the Rust
// `impl Display for HLCError` (SubstrateTypes rust/src/hlc/display_for_hlc_error.rs).
//
// `proposalRequired` and `nonProposalCannotUseProposalVerb` are Swift-only
// cases: Rust has no such variants, so they have no Rust text to mirror.

import Foundation
import SubstrateTypes

extension SubstrateError: CustomStringConvertible, LocalizedError {

    /// The developer-facing text of this error: the single source of truth for
    /// every Swift rendering surface. Matches Rust's `Display` for the shared cases.
    public var description: String {
        switch self {
        case let .invalidStateTransition(from, to, verb):
            return "invalid transition \(Self.rustStateName(from)) --\(verb)--> \(Self.rustStateName(to))"
        case .missingLatticeAnchor:
            return "missing lattice anchor (I-16)"
        case .invalidNounType:
            return "invalid noun type"
        case let .rowNotFound(id):
            return "row not found: \(Self.rustRowIdDebug(id))"
        case let .alreadyTombstoned(id):
            return "row already tombstoned: \(Self.rustRowIdDebug(id))"
        case let .counterExhausted(error):
            return "audit stamp refused: \(Self.rustHLCErrorText(error))"
        case let .forbiddenStateCombination(reason):
            return "forbidden combination: \(reason)"
        case .proposalRequired:
            // Swift-only case: Rust has no counterpart.
            return "proposal required"
        case .nonProposalCannotUseProposalVerb:
            // Swift-only case: Rust has no counterpart.
            return "non-proposal row cannot use a proposal verb"
        }
    }

    /// The `LocalizedError` description, identical to `description`, so
    /// `localizedDescription` and string interpolation agree.
    public var errorDescription: String? { description }

    /// A row state as Rust's derived `Debug` prints it: the PascalCase variant name.
    /// An explicit switch rather than a capitalized `RowState.description`, so a
    /// new RowState case is a compile error here instead of a silently wrong name.
    private static func rustStateName(_ state: RowState) -> String {
        switch state {
        case .active: return "Active"
        case .pending: return "Pending"
        case .contested: return "Contested"
        case .accepted: return "Accepted"
        case .superseded: return "Superseded"
        case .decayed: return "Decayed"
        case .withdrawn: return "Withdrawn"
        case .expired: return "Expired"
        case .rejected: return "Rejected"
        case .tombstoned: return "Tombstoned"
        }
    }

    /// An HLCError as Rust's `Display` prints it. An explicit switch, so a new
    /// HLCError case is a compile error here instead of a silently wrong text.
    private static func rustHLCErrorText(_ error: HLCError) -> String {
        switch error {
        case .counterExhausted:
            return "HLC counter exhausted: no representable successor stamp"
        case let .invalidWireLength(length):
            return "HLC wire length must be 16, got \(length)"
        }
    }

    /// A row id as Rust's derived `Debug` of `RowId(pub u128)` prints it:
    /// "RowId(" + the UUID's 16 bytes read big-endian as a UInt128, in decimal + ")".
    private static func rustRowIdDebug(_ id: UUID) -> String {
        let b = id.uuid
        let bytes: [UInt8] = [
            b.0, b.1, b.2, b.3, b.4, b.5, b.6, b.7,
            b.8, b.9, b.10, b.11, b.12, b.13, b.14, b.15,
        ]
        var value: UInt128 = 0
        for byte in bytes {
            value = (value << 8) | UInt128(byte)
        }
        return "RowId(\(value))"
    }
}
