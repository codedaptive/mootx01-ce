// HybridRecall.swift
//
// Hybrid retrieval composition: vector kNN plus BM25 keyword
// scoring fused via Reciprocal Rank Fusion (RRF), with optional
// Maximal Marginal Relevance (MMR) diversification on the
// merged candidate list. Per paper section 10.2.
//
// The hybrid recall lives in CorpusKit because both inputs (vector
// hits from SynapseKit + keyword hits from BM25Index) are CorpusKit
// concerns. NeuronKit's reasoning layer composes higher-level
// recall pipelines on top.
//
// Fusion (Engine/Fusion.swift) performs the RRF. HybridRecall builds the per-lane
// ranked lists and raw-score maps, then calls Fusion.fuse(rankedLists:laneScores:weights:rrfK:).
//
// Recall reports telemetry to IntellectusLib. Emit calls sit at the operation boundary,
// after the result is assembled, so they cannot change the ranking. The recall path
// always reads startTime and endTime; the metric values are @autoclosure arguments of
// Intellectus.report, so they are not built when monitoring is off.

public enum HybridRecall {}
