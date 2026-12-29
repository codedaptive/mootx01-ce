// SubstrateError.swift
//
// The errors the `Substrate` verbs return.

import Foundation
import SubstrateTypes

public enum SubstrateError: Error, Equatable {
    case invalidStateTransition(from: RowState, to: RowState, verb: String)
    case missingLatticeAnchor
    case invalidNounType
    case rowNotFound(UUID)
    case forbiddenStateCombination(String)
    case alreadyTombstoned(UUID)
    /// The audit clock has no next stamp; the verb wrote nothing.
    case counterExhausted(HLCError)
    case proposalRequired
    case nonProposalCannotUseProposalVerb
}
