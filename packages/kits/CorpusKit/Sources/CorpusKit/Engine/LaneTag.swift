// LaneTag.swift
//
// LaneTag is defined canonically in SynapseKit (DenseHit.swift), the lower kit
// (CorpusKit depends on SynapseKit). CorpusKit ALIASES it here rather than
// defining a second enum: two byte-identical Swift enums are still DISTINCT
// TYPES, which makes `.binaryDense` ambiguous in any consumer that imports both
// SynapseKit and CorpusKit (e.g. ARIA_MCP). One type, aliased.

import SynapseKit

// MARK: - LaneTag (aliased from SynapseKit, the canonical owner)

/// Identifies which retrieval lane produced a score in FusedHit.perLane.
/// The canonical enum lives in SynapseKit.DenseHit; this alias gives CorpusKit
/// consumers the same single type. New lanes are added to SynapseKit's enum,
/// never as a second local definition.
public typealias LaneTag = SynapseKit.LaneTag
