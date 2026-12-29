// FormalConcepts+Input.swift
//
// The input to `FormalConcepts`: the recall frame, the miner bounds, the
// implication caps and the caller's instant the recall runs at.

import Foundation
import GeniusLocusKit
import SubstrateML

extension FormalConcepts {
    public struct Input: Sendable {
        /// The estate recall frame.
        public let frame: RecallFrame
        /// Bounding parameters for the miner.
        public let miner: BoundedConceptMiner
        /// Hard cap on the number of D-G implications to emit. Set to
        /// `Int.max` for uncapped enumeration. When the cap triggers,
        /// `output.implications.isTruncated == true`.
        public let maxImplications: Int
        /// Maximum premise size for D-G implications. Pseudo-intents with
        /// `|premise| > maxPremiseSize` are silently skipped (not truncated).
        /// Set to `Int.max` to place no size limit.
        public let maxPremiseSize: Int
        public let now: Date

        /// An input whose recall runs at `now`, the caller's instant.
        public init(
            frame: RecallFrame,
            miner: BoundedConceptMiner,
            maxImplications: Int = 200,
            maxPremiseSize: Int = 4,
            now: Date
        ) {
            self.frame = frame
            self.miner = miner
            self.maxImplications = maxImplications
            self.maxPremiseSize = maxPremiseSize
            self.now = now
        }
    }
}
