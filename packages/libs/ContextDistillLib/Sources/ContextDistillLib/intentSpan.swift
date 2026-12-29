// intentSpan.swift
// Port of the intent-span selection layer from distill_plus_converter.py.
//
// Public entry point:
//   intentSpan(_:trailer:peerDialogue:bounded:) — mirrors intent_span (without _combine)
// Its helpers (dependencyClosure, selectionBytes, renderExact, portableSpanOffsets, sourceOccurrences,
// sentenceInitial, projectIntentTrailer) each live in a file of the same name.
//
// Design rules:
//   - No regex engine; pattern matching is hand-written scanners.
//   - Index unit: unicodeScalars (code points). Python str indices are code points.
//   - Integer division: Python // is floor division and Swift / truncates; all operands are non-negative, so both give the same result.
//   - Source-offset sorts preserve input order for equal keys, as in Python.
//   - No Date(), no randomness. Pure functions.
//
// Produces core text, selected_source_spans and selection_details. trailer_projection
// is computed here for the budget math and is included in selection_details.
//
// Over the line limit: intentSpan is one function carrying the whole selection recipe; it is kept whole.

import Foundation

// MARK: - Constants (mirrors Python constants)

private let intentSpanVersion = "intent-span-v22-authority-closure"

/// Selects complete exact source atoms with deterministic dependencies.
///
/// Mirrors Python's ``intent_span`` (without the _combine call).
///
/// Returns an ``IntentSpanResult`` with:
///   - `core`: concatenated selected atom text
///   - `selectedSpans`: per-atom metadata with UTF-8 byte offsets
///   - `selectionDetails`: full metadata, including `trailer_projection`
public func intentSpan(
    _ source: String,
    trailer: String,
    peerDialogue: Bool = false,
    bounded: Bool = false
) -> IntentSpanResult {
    let scalars = Array(source.unicodeScalars)

    // --- atoms, hard, coverage, unsupported, mode_details ---
    let atomsResult = intentAtoms(scalars, peerDialogue: peerDialogue)
    let atoms = atomsResult.atoms
    if bounded && atoms.count > selectionMaxAtoms {
        return selectionBudgetFallback(source, atomCount: atoms.count)
    }
    let hard = atomsResult.hardIDs
    let coverage = atomsResult.coverageIDs
    let unsupported = atomsResult.unsupported
    let mode = atomsResult.mode

    // --- derived_answer_omitted: blank the generated-transform span ---
    // Mirror Python: if omitted, replace that source region with spaces so
    // project_intent_trailer cannot anchor trailer fields into the transform.
    var projectionScalars = scalars
    var excludedProjectionSpans: [[String: Any]] = []
    if mode == "document-exchange",
       let omitted = atomsResult.modeExtras["derived_answer_omitted"] as? [String: Any],
       let omStart = omitted["start"] as? Int,
       let omEnd = omitted["end"] as? Int,
       omStart >= 0, omEnd >= omStart, omEnd <= scalars.count {
        // Replace [omStart, omEnd) with spaces (preserves code-point offsets).
        for i in omStart ..< omEnd {
            projectionScalars[i] = Unicode.Scalar(0x20)!  // space
        }
        excludedProjectionSpans.append([
            "start": omStart,
            "end": omEnd,
            "reason": "generated-transform-not-source-evidence",
        ])
    }

    // --- project_intent_trailer (needed for correct budget math) ---
    let projectedTrailerResult = projectIntentTrailer(
        scalars: projectionScalars,
        trailer: trailer
    )
    let projectedTrailer = projectedTrailerResult.projected
    var projection = projectedTrailerResult.projection
    projection["excluded_source_spans"] = excludedProjectionSpans

    // --- initial selection: dependency closure of hard ∪ coverage ---
    let atomByID = Dictionary(uniqueKeysWithValues: atoms.map { ($0.atomID, $0) })
    var selected: Set<Int>
    if atoms.isEmpty {
        selected = []
    } else {
        selected = dependencyClosure(atomByID: atomByID, initial: hard.union(coverage))
    }

    // --- budget ---
    let budgetPercent: Int
    if mode == "document-exchange"
        && !(atomsResult.modeExtras["protected_document_structure"] as? Bool ?? false) {
        budgetPercent = 35
    } else {
        budgetPercent = 55
    }
    let srcBytes = source.utf8.count
    let budget = max(
        512,
        srcBytes * budgetPercent / 100 - projectedTrailer.utf8.count
    )

    // --- preserve_all_short ---
    let preserveAllShort = srcBytes <= 512 || (mode == "document" && srcBytes <= 2048)
    if preserveAllShort {
        selected = atoms.isEmpty ? [] : dependencyClosure(
            atomByID: atomByID,
            initial: Set(atomByID.keys)
        )
    }

    // --- pre-compute per-atom caches ---
    var termsByID: [Int: Set<String>] = [:]
    var relevanceByID: [Int: Int] = [:]
    var normalizedByID: [Int: String] = [:]
    for atom in atoms {
        termsByID[atom.atomID] = Set(normalizedTerms(atom.text))
        relevanceByID[atom.atomID] = intentRelevance(atom)
        normalizedByID[atom.atomID] = normalizedAtomText(atom)
    }

    // --- greedy budget loop ---
    // remaining excludes already-selected atoms, heading and answer-heading atoms, and peer-speaker-prefix atoms.
    var remaining: [IntentAtom] = atoms.filter {
        !selected.contains($0.atomID)
        && $0.kind != "heading" && $0.kind != "answer-heading"
        && $0.kind != "peer-speaker-prefix"
    }
    var budgetRejected: [[String: Any]] = []

    // Selected terms are updated as atoms are admitted; rebuilding them from `selected`
    // each iteration would be quadratic in the atom count. Only newly admitted ids are added.
    var selectedTerms = Set<String>()
    for id in selected { selectedTerms.formUnion(termsByID[id] ?? []) }
    var selectedNormalized = Set(selected.compactMap { normalizedByID[$0] })

    // Dependency closure retains every selected id, so the selected set only grows.
    // Each candidate's maximum overlap is monotone: initialize it once and fold in
    // newly admitted ids instead of an O(R^2 * S) recompute over all selected ids.
    // This array stays parallel to `remaining`, including ids pulled in by closure.
    var maxOverlaps = remaining.map { atom in
        let terms = termsByID[atom.atomID] ?? []
        return selected.compactMap { termsByID[$0] }.map {
            overlapPermille(terms, $0)
        }.max() ?? 0
    }

    while !remaining.isEmpty {

        // Rank remaining atoms by (utility, relevance, -start).
        // Mirror Python: utility = relevance*1000 + novelty*120 - max_overlap*300
        var bestIndex: Int? = nil
        var bestUtility = Int.min
        var bestRelevance = Int.min
        var bestNegStart = Int.min

        for (index, atom) in remaining.enumerated() {
            let terms = termsByID[atom.atomID] ?? []
            let novelty = terms.subtracting(selectedTerms).count
            let maxOverlap = maxOverlaps[index]
            let relevance = relevanceByID[atom.atomID] ?? 0
            let utility = relevance * 1000 + novelty * 120 - maxOverlap * 300
            let negStart = -atom.start

            if utility > bestUtility
                || (utility == bestUtility && relevance > bestRelevance)
                || (utility == bestUtility && relevance == bestRelevance && negStart > bestNegStart) {
                bestIndex = index
                bestUtility = utility
                bestRelevance = relevance
                bestNegStart = negStart
            }
        }
        guard let bestIndex else { break }
        let atom = remaining.remove(at: bestIndex)
        maxOverlaps.remove(at: bestIndex)

        if let norm = normalizedByID[atom.atomID], selectedNormalized.contains(norm) {
            budgetRejected.append([
                "atom_id": atom.atomID,
                "kind": atom.kind,
                "bytes": atom.text.utf8.count,
                "reason": "exact-duplicate",
            ])
            continue
        }

        // Budget check: propose = dependency closure of selected ∪ {atom}.
        let proposed = dependencyClosure(
            atomByID: atomByID,
            initial: selected.union([atom.atomID])
        )
        if selectionBytes(scalars: scalars, atoms: atoms, selected: proposed) <= budget {
            for id in proposed.subtracting(selected) {
                if let terms = termsByID[id] {
                    selectedTerms.formUnion(terms)
                    // Closure may select an id still in remaining; include its self-overlap too.
                    for (index, candidate) in remaining.enumerated() {
                        maxOverlaps[index] = max(maxOverlaps[index],
                            overlapPermille(termsByID[candidate.atomID] ?? [], terms))
                    }
                }
                if let norm = normalizedByID[id] { selectedNormalized.insert(norm) }
            }
            selected = proposed
        } else {
            budgetRejected.append([
                "atom_id": atom.atomID,
                "kind": atom.kind,
                "bytes": atom.text.utf8.count,
                "reason": "complete-atom-does-not-fit",
            ])
        }
    }

    // --- render ---
    let (core, rawSpans) = renderExact(
        scalars: scalars, atoms: atoms, selected: selected, hardIDs: hard)
    let selectedBytes = core.utf8.count
    var finalUnsupported = unsupported
    if !atoms.isEmpty && core.unicodeScalars.allSatisfy(isPythonWhitespace) {
        finalUnsupported = Array(Set(finalUnsupported).union(["no-complete-atom-fits-budget"])).sorted()
    }

    // --- hard_closure: dependency closure of hard ∪ coverage ---
    let hardClosure = atoms.isEmpty ? Set<Int>()
        : dependencyClosure(atomByID: atomByID, initial: hard.union(coverage))

    // --- attach UTF-8 byte offsets to spans ---
    let portableSpans = portableSpanOffsets(scalars: scalars, spans: rawSpans)

    // --- assemble selection_details ---
    // Mirror Python: details = {"selection": ..., "intent_span_version": ..., **mode_details, ...}
    var details: [String: Any] = [
        "selection": "intent-span-exact-source-atoms",
        "intent_span_version": intentSpanVersion,
    ]
    details["mode"] = mode
    for (k, v) in atomsResult.modeExtras { details[k] = v }
    // Core budget and selection metrics.
    details["core_budget_bytes"] = budget
    details["core_budget_percent"] = budgetPercent
    details["selected_core_bytes"] = selectedBytes
    details["budget_overflow"] = selectedBytes > budget
    details["empty_core"] = core.unicodeScalars.allSatisfy(isPythonWhitespace)
    details["preserve_all_short_document"] = preserveAllShort
    details["hard_required_atom_ids"] = hard.sorted()
    details["query_coverage_atom_ids"] = coverage.sorted()
    details["dependency_closed_atom_ids"] = hardClosure.sorted()
    details["budget_rejected_atoms"] = budgetRejected
    details["unsupported_shapes"] = finalUnsupported
    // trailer_projection is included in selection_details.
    details["trailer_projection"] = projection
    details["exact_source_spans"] = true

    return IntentSpanResult(
        core: core,
        selectedSpans: portableSpans,
        selectionDetails: details,
        projectedTrailer: projectedTrailer
    )
}
