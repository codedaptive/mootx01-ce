// AutoReindexVocabGrowth.swift
//
// The vocabulary-growth thresholds that trigger `CorpusGrowthProbe.reindex` (CorpusGrowthProbe.swift).

import Foundation
import GeniusLocusKit
import OSLog

// MARK: - Auto-reindex threshold (vocabulary-growth trigger)

/// Fractional vocabulary growth required to trigger an auto-reindex.
///
/// The retrain trigger fires on VOCABULARY drift, not raw chunk count:
/// distributional embeddings (RI / LSA) freeze their vocabulary at
/// training time, so what degrades dense recall is novel TERMS going OOV, not
/// chunks per se. The maintained counts table makes the live vocabulary
/// size a cheap, always-current read, so the gate measures the fraction by which
/// the vocabulary has grown since the last retrain.
///
/// When `(liveVocab − lastReindexVocab)` reaches `lastReindexVocab × this
/// fraction` (or the absolute floor below, whichever is larger), the dreaming
/// daemon calls `CorpusGrowthProbe.reindex`. 0.10 (10% vocabulary growth) is the
/// documented starting value — proportional, so a large corpus tolerates more
/// absolute drift before the expensive full retrain, while a small one retrains
/// sooner. Callers may override via `DreamingDaemon.init`.
public let autoReindexVocabGrowthFraction: Double = 0.10

/// Absolute floor on new vocabulary terms before an auto-reindex, regardless of
/// the fraction. Dominates at small vocabularies, where a 10% fraction would be
/// a handful of terms and cause thrashing; also the effective cold-start gate.
/// 25 new terms is the documented starting value; overridable via
/// `DreamingDaemon.init`.
public let autoReindexVocabGrowthFloor: Int = 25
