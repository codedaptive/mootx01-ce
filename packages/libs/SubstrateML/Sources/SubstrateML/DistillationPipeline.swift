// DistillationPipeline.swift
// This file is over 150 lines because `run` is one 252-line function whose five stages share the
// incidence matrix and vocabulary, and the private `DistillationOutput.failure` serves only it.
//
// Full five-stage cold-path distillation algorithm per
// SUBSTRATEML_SPEC § 5.24.4,
// with the Stage 5 rendering contract of SUBSTRATEML_SPEC § 5.24.4:
// the output is token-economical prose (a dense parallel rendering of the
// item, zero inline metadata), NOT a feature bag and NOT a bracketed
// header format. Confidence, SNR, and delta type remain fields of
// DistillationOutput for the generation-time caller's logging/telemetry;
// they are never embedded in the rendering.
//
// Output must be bit-identical across ports; the conformance vectors pin
// DistillationOutput for matching (query, memories) inputs.
//
// Callers:
//   NeuronKit.distillCluster  — thin lens wrapper that supplies the
//                               LatticeLib HMM feature extraction seam
//                               (NeuronKit.hmmFeatureExtractor)
//   GLK distillation paths    — drain-stage + sweep write the rendering
//                               into the drawer's representation columns
//
// Prerequisite types (DeltaType, DeltaFeatureExtractor, DistillationFeatureType,
// TypedDecayWeighting, ExtractedFeature, DistillationSNR, FeatureGraph,
// DistillationScorer) live in their canonical files:
//   DeltaType.swift, DeltaFeatureExtractor.swift, TypedDecayWeighting.swift,
//   ExtractedFeature.swift, DistillationSNR.swift, FeatureGraph.swift, DistillationScorer.swift
// Stage 5 delegates complete, source-ordered rendering to ContextDistillLib.

import Foundation
import SubstrateTypes
import ContextDistillLib

// MARK: - DistillationPipeline

/// The five-stage cold-path distillation pipeline.
///
/// Pure function — no I/O, no state. Feature extraction is injected via
/// `FeatureExtractor` so callers (NeuronKit) supply the LatticeLib HMM tagger
/// (`NeuronKit.hmmFeatureExtractor`) or a test stub
/// (`DistillationPipeline.defaultExtractor`).
///
/// Stage 1: Build feature incidence matrix from extractFeatures.
/// Stage 2: Apply typed decay weighting (if timestamps), compute SNR gate,
///          apply structural recurrence threshold (df ≥ 2/M).
/// Stage 2.5: DeltaFeatureExtractor pass on failing features; rescue
///             CONVERGENT sequences.
/// Stage 3: Build PMI coherence graph, select dominant component (F*).
/// Stage 4: Compute structural scores on F*.
/// Stage 5: Compute confidence, optionally render complete source-ordered text,
///          compute featureFingerprint.
public enum DistillationPipeline {

    /// Feature extractor signature. Called once per (memory, featureType) pair.
    /// Returns extracted features; docFrequency field is ignored (set by pipeline).
    public typealias FeatureExtractor =
        @Sendable (String, DistillationFeatureType) -> [ExtractedFeature]

    // MARK: - run()

    /// Execute the five-stage distillation pipeline on a memory cluster.
    ///
    /// - Parameters:
    ///   - input: the reduction units (one item's sentences for intra-item
    ///     distillation), optional timestamps, source id, source IDs.
    ///   - extractFeatures: feature extraction function (injected by caller).
    ///   - intraItem: distill a SINGLE item from its own units (sentences) rather
    ///     than a cross-memory cluster. This turns off the pipeline's cross-memory
    ///     consensus machinery, which otherwise discards a single item's signal:
    ///       • SNR hold — a single item never grows, so the "wait for the cluster
    ///         to accumulate more members" hold does not apply; the item is reduced
    ///         now from whatever recurring structure it carries (confidence
    ///         annotates quality / injection depth rather than blocking).
    ///       • PMI dominant-component pruning — a single document is ONE coherent
    ///         thing, so EVERY recurring feature is its content. "Pick the single
    ///         shared theme across memories" would split the item and drop real
    ///         content. Intra-item keeps all structural features.
    ///     Default false preserves the cross-memory cluster behaviour.
    ///   - renderLimits: the caller's reference-expansion bounds. Non-nil produces
    ///     complete source-ordered text under those limits; nil skips rendering
    ///     while preserving all structural analysis and fingerprint results. There
    ///     is no default: the engine holds no settings, so the caller says which
    ///     limits apply (ContextDistillLib 3.0.0 reads no limits of its own).
    /// - Returns: DistillationOutput with distilledText, confidence, featureFingerprint.
    public static func run(
        input: DistillationInput,
        extractFeatures: FeatureExtractor,
        intraItem: Bool = false,
        renderLimits: ReferenceExpansionLimits?
    ) -> DistillationOutput {
        // Five pipeline stages share the incidence matrix, vocabulary, and feature array.
        // Extracting sub-functions would require threading these large structures through
        // parameter lists — the monolithic body keeps all state in one stack frame.
        let M = input.M
        guard M >= 1 else {
            return .failure(snr: 0, reason: "Empty cluster")
        }

        // ── Stage 1: Feature extraction and incidence matrix ──────────────────

        // Collect extracted features per memory
        let perMemoryFeatures: [[ExtractedFeature]] = input.memoryContents.map { memory in
            var features: [ExtractedFeature] = []
            for featureType in DistillationFeatureType.allCases {
                features += extractFeatures(memory, featureType)
            }
            return features
        }

        // Build vocabulary (unique feature values in encounter order). The key is
        // the stemmed `value`; the first surface form seen for each stem is kept
        // as the display form for the factoid prose.
        var vocabOrder: [String] = []
        var vocabIndex: [String: Int] = [:]
        // Also track the feature type and display surface for each vocab entry.
        var vocabTypes: [DistillationFeatureType] = []
        var vocabDisplay: [String] = []

        for features in perMemoryFeatures {
            for feature in features {
                if vocabIndex[feature.value] == nil {
                    vocabIndex[feature.value] = vocabOrder.count
                    vocabOrder.append(feature.value)
                    vocabTypes.append(feature.type)
                    vocabDisplay.append(feature.display)
                }
            }
        }

        let V = vocabOrder.count
        guard V > 0 else {
            return .failure(snr: 0, reason: "No features extracted from memories")
        }

        // Build incidence matrix: X[i][j] = true iff feature j appears in memory i
        let incidence: [[Bool]] = (0..<M).map { i in
            let present = Set(perMemoryFeatures[i].map { $0.value })
            return vocabOrder.map { present.contains($0) }
        }

        // ── Stage 2: Frequency scoring, SNR gate, structural (recurrence) threshold ──────────

        // Compute doc frequencies for each feature. Carry the display surface
        // form so the factoid prose renders readable words, not stems.
        var allFeatures: [ExtractedFeature] = vocabOrder.enumerated().map { j, value in
            ExtractedFeature(type: vocabTypes[j], value: value, docFrequency: 0,
                             display: vocabDisplay[j])
        }

        let timestamps = input.memoryTimestamps
        if let ts = timestamps, ts.count == M, let refDate = ts.max() {
            // Weighted: type-specific decay
            for j in 0..<V {
                let presenceTimestamps = (0..<M).compactMap { i -> Date? in
                    incidence[i][j] ? ts[i] : nil
                }
                let df = Float32(presenceTimestamps.count) / Float32(M)
                let wdf = TypedDecayWeighting.weightedDocFrequency(
                    featureType: allFeatures[j].type,
                    presenceTimestamps: presenceTimestamps,
                    allMemoryTimestamps: ts,
                    referenceDate: refDate
                )
                allFeatures[j].docFrequency = df
                allFeatures[j].weightedDocFrequency = wdf
            }
        } else {
            // Uniform: plain doc frequency
            for j in 0..<V {
                let count = Float32((0..<M).filter { i in incidence[i][j] }.count)
                let df = count / Float32(M)
                allFeatures[j].docFrequency = df
                allFeatures[j].weightedDocFrequency = df
            }
        }

        // SNR gate: check cluster quality before running full distillation
        let snrResult = DistillationScorer.computeSNR(features: allFeatures, M: M)
        if !intraItem && !snrResult.readyToDistill {
            return .failure(
                snr: snrResult.snr,
                reason: "SNR \(snrResult.snr) < 2.0: cluster is episodically dense, not ready")
        }

        // Apply the structural (recurrence) threshold: keep features that recur
        // across ≥2 of the item's units; the one-off tail is episodic.
        var (passing, failing) = DistillationScorer.applyStructuralThreshold(
            features: allFeatures, M: M)

        // ── Stage 2.5: Delta pre-pass ─────────────────────────────────────────
        //
        // For failing features, group by predicate key (part before ":" in value).
        // Analyze each key's value sequence across memories for convergence.
        // Promote CONVERGENT terminal values to the passing set.

        var deltaTypeForFactoid: DeltaType? = nil

        if !failing.isEmpty {
            // Build a map: predicate key → list of (memory index, full feature value)
            var keyToOccurrences: [String: [(memIdx: Int, value: String)]] = [:]
            for (i, features) in perMemoryFeatures.enumerated() {
                for feature in features {
                    let key: String
                    if let colonIdx = feature.value.firstIndex(of: ":") {
                        key = String(feature.value[..<colonIdx])
                    } else {
                        key = feature.value
                    }
                    keyToOccurrences[key, default: []].append((memIdx: i, value: feature.value))
                }
            }

            let failingValues = Set(failing.map { $0.value })

            for (_, occurrences) in keyToOccurrences {
                // Skip keys with no failing features
                let hasFailingFeature = occurrences.contains { failingValues.contains($0.value) }
                guard hasFailingFeature else { continue }

                // Sort by memory index (chronological)
                let sorted = occurrences.sorted { $0.memIdx < $1.memIdx }

                // Build categorical sequence
                let catSeq: [(value: String, timestamp: Date)]
                if let ts = timestamps, ts.count == M {
                    catSeq = sorted.map { (value: $0.value, timestamp: ts[$0.memIdx]) }
                } else {
                    // No timestamps: use the occurrence rank within this key's sequence (seconds from epoch) as the ordering proxy.
                    catSeq = sorted.enumerated().map { (idx, item) in
                        (value: item.value, timestamp: Date(timeIntervalSince1970: Double(idx)))
                    }
                }

                let analysis = DeltaFeatureExtractor.analyzeCategorical(sequence: catSeq)

                if analysis.deltaType == .convergent {
                    // Promote the terminal value's feature if it's in the failing set
                    let terminal = analysis.terminalValue
                    if failingValues.contains(terminal),
                       let idx = failing.firstIndex(where: { $0.value == terminal }) {
                        var promoted = failing[idx]
                        promoted.weightedDocFrequency = analysis.confidence
                        promoted.docFrequency = passing.isEmpty ? 0.5 : promoted.docFrequency
                        passing.append(promoted)
                        if deltaTypeForFactoid == nil {
                            deltaTypeForFactoid = analysis.deltaType
                        }
                    }
                }
            }
        }

        guard !passing.isEmpty else {
            return .failure(snr: snrResult.snr, reason: "No features survived threshold or delta pre-pass")
        }

        // ── Stage 3: PMI coherence graph and dominant component ───────────────

        // Build incidence matrix restricted to passing features
        let passingValues = Set(passing.map { $0.value })
        let passingIndices = vocabOrder.enumerated().compactMap { j, value in
            passingValues.contains(value) ? j : nil
        }

        let restrictedIncidence: [[Bool]] = (0..<M).map { i in
            passingIndices.map { j in incidence[i][j] }
        }

        let graph = DistillationScorer.buildPMIGraph(
            thresholdFeatures: passing,
            incidenceMatrix: restrictedIncidence,
            M: M
        )
        var selected: [ExtractedFeature]
        if intraItem {
            // Intra-item: the item is ONE coherent thing — every recurring,
            // non-stopword feature is its content. Keep them all (the PMI graph
            // is the cross-memory "single shared theme" pruner and would split
            // the document and drop real content).
            selected = passing
        } else {
            selected = DistillationScorer.selectDominantComponent(graph: graph)
            // Ubiquity inclusion: a feature present in (near) ALL members is the
            // spine — yet PMI isolates it. A feature in every member has
            // p(f∧x) = p(x), so PMI(f,x) = log₂(1) = 0 with EVERY other feature,
            // giving it no positive edges, so selectDominantComponent drops it,
            // silently discarding the most central feature. Re-add any passing
            // feature in ≥ M-1 of the M members not already selected: core by
            // ubiquity, not frequent-but-independent noise.
            let ubiquityThreshold = Float32(M - 1) / Float32(M)
            let selectedValues = Set(selected.map { $0.value })
            for f in passing where f.docFrequency >= ubiquityThreshold
                && !selectedValues.contains(f.value) {
                selected.append(f)
            }
        }

        guard !selected.isEmpty else {
            return .failure(snr: snrResult.snr, reason: "PMI graph produced no dominant component")
        }

        // ── Stage 4: Structural scores ────────────────────────────────────────
        DistillationScorer.computeStructuralScores(features: &selected)

        // ── Stage 5: Confidence, rendering, fingerprint ───────────────────────

        let confidence = DistillationScorer.computeConfidence(
            selected: selected, allThreshold: passing)
        let uncertain = confidence >= 0.4 && confidence < 0.7

        // Preserve source order and unit boundaries independently of structural
        // selection. Reserved/invalid input fails unchanged, never to a skim.
        let distilledText: String
        if let renderLimits {
            let source = input.memoryContents.joined(separator: "\n")
            distilledText = (try? CompleteContentReducer.distill(source, limits: renderLimits).text) ?? source
        } else {
            distilledText = ""
        }

        // Feature fingerprint: OR-reduce of featureHash for each selected feature
        let fingerprint = selected.reduce(Fingerprint256.zero) { acc, feature in
            acc.union(featureHash(feature.value))
        }

        return DistillationOutput(
            distilledText: distilledText,
            confidence: confidence,
            uncertain: uncertain,
            snr: snrResult.snr,
            deltaType: deltaTypeForFactoid,
            succeeded: confidence >= 0.4,
            failureReason: confidence < 0.4 ? "Confidence \(confidence) below 0.4 threshold" : nil,
            featureFingerprint: fingerprint
        )
    }
}

// MARK: - DistillationOutput convenience

private extension DistillationOutput {
    /// Construct a failure output with zero fingerprint.
    static func failure(snr: Float32, reason: String) -> DistillationOutput {
        DistillationOutput(
            distilledText: "",
            confidence: 0,
            uncertain: false,
            snr: snr,
            deltaType: nil,
            succeeded: false,
            failureReason: reason,
            featureFingerprint: .zero
        )
    }
}
