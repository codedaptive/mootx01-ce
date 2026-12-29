// AriaV2RecallLensOperation.swift — the frozen recall and lens roster.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// The frozen read-only recall and lens roster.  These requests are
/// the admission boundary for the typed v2 implementation.
public enum AriaV2RecallLensOperation: String, Sendable, CaseIterable {
    case recallPrecise = "moot_recall_precise", recallTemporal = "moot_recall_temporal"
    case recallConnected = "moot_recall_connected", recallShaped = "moot_recall_shaped"
    case recallScoped = "moot_recall_scoped", recallComposed = "moot_recall_composed"
    case recallDistilled = "moot_recall_distilled", recallVague = "moot_recall_vague"
    case recallWalk = "moot_recall_walk"
    case lensKeystones = "moot_lens_keystones", lensConstellation = "moot_lens_constellation"
    case lensFreeAssociation = "moot_lens_free_association", lensThemeWeather = "moot_lens_theme_weather"
    case lensLatentThemes = "moot_lens_latent_themes", lensBias = "moot_lens_bias"
    case lensDrift = "moot_lens_drift", lensNodeMotion = "moot_lens_node_motion"
    case lensCohesion = "moot_lens_cohesion", lensContradiction = "moot_lens_contradiction"
    case lensTrustSynthesis = "moot_lens_trust_synthesis", lensPartialCue = "moot_lens_partial_cue"
    case lensAnticipate = "moot_lens_anticipate", lensSuccessors = "moot_lens_successors"
    case lensOverlap = "moot_lens_overlap", lensDivergence = "moot_lens_divergence"
    case lensAssociations = "moot_lens_associations", lensConcepts = "moot_lens_concepts"
    case lensApriori = "moot_lens_apriori", lensMoment = "moot_lens_moment"
    case lensRhythm = "moot_lens_rhythm", lensPrecedence = "moot_lens_precedence"
    case lensComplexity = "moot_lens_complexity"
}
