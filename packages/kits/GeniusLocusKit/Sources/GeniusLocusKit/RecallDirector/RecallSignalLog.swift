// RecallSignalLog.swift
//
// DEVELOPER MODE emits the current "best" version of the search results and
// dumps all the signals to a log file, so the math can be analysed for
// improvements without re-running the data. Developer mode may produce
// different answers from non-developer mode; that is EXPECTED BEHAVIOUR,
// because new algorithms are tested in developer mode without breaking the
// main product behaviour.
//
// The recall signal log: developer mode's record of every scored recall
// (every path that calls the Ranker), written by `RecallRanker` when a host
// has configured a log for the estate. It exists so the atomic signal
// values behind every score can be analysed across many searches offline
// (which formula fits the evidence) without going back to the program, a
// job the returned hit list cannot do: it carries only the selected rows.
// Off unless configured; never affects ranking; a write failure is logged
// and swallowed, never thrown into a recall.
// DEVELOPER MODE: this file and its siblings (RecallSignalLog+header.swift,
// RecallSignalLog+line.swift, RecallSignalLogTarget.swift,
// GeniusLocusKit+configureSignalLog.swift), the estate's configured log and
// the Ranker's writer exist only under the `MOOTX01_DEVELOPER` compile condition (the
// package trait `Developer`, on in this package's own test build and in the
// benchmark harness's product build, absent from a shipping build).
// With a log configured the unionBest lane scores
// the cross column for the WHOLE pool (bounded by the profile ceiling), so
// every row carries every signal.
//
// Per scored recall: one QUERY HEADER line, then one ROW line per slot of
// the candidate pool, selected or not (keys in this fixed order, numbers with
// six decimals):
//   header {"kind":"query", "runId": the configured run id or null (the
//     join key with the harness's answer file for the run; the query text
//     joins within it), "query": text, "formula": the Ranker formula name,
//     "scoring": the scoring strategy (matrixAware, raw, rrf,
//     discriminative), "pool": the row count, "denseFactor": the dense
//     discrimination factor, "parameters": the resolved formula parameter
//     table (keys sorted), "budget": the resolved per-column budget (locus,
//     bm25, vector, span, cross, fieldFit, matrix, graph, preference,
//     agreement) or null when the path resolves none, "laneWeights": the
//     Shape lane weights the Ranker read, keyed as `laneWeightKeys`,
//     "formulas": every formula the row lines score, in library order
//     (ADR-034)}
//   row {"query": text, "id": candidate id, "selectedRank": 1-based rank in
//     the returned list or 0 when not returned, "formula", "final": the
//     formula's score, "raw": the row's lane-max relevance (`buffer.final`
//     after step 6, the input the `raw`, `discriminative` and `crossRerank`
//     formulas read), "locus", "bm25", "vector", "dense": the normalised
//     lane columns, "span": raw best span cosine or null when not scored,
//     "cross": raw best cross-encoder logit or null when not scored,
//     "fieldFit", "coOccurrence", "temporal", "graph", "preference": the
//     normalised cold-path columns, "sources": the source mask, "ranks":
//     {lane: 1-based rank} for every lane that listed the row,
//     "denseSignals": {model id: normalised cosine} per voting dense
//     provider, "magnitudes": {column: value} for every column step 6
//     scaled, as it stood before scaling (`RecallCandidateBuffer.magnitudeKeys`
//     order), or null on the hybrid and corpus-only rows, which step 6
//     never scales, "formulaScores": {formula: the row's score under that
//     formula with its own resolved parameters} and "formulaRanks": {formula:
//     the row's 1-based rank in that formula's order, score descending then
//     id ascending} for every formula in the library, in library order
//     (ADR-034: one retrieval, every formula's answer)}

#if MOOTX01_DEVELOPER
import Foundation

enum RecallSignalLog {

    /// The door that writes the configured file itself. Every other door
    /// writes a sibling file whose name carries the door as a prefix.
    static let defaultDoor = "memory_search"

    /// The file a recall writes its log rows to: the
    /// configured path when the request names no door or the default door
    /// (`memory_search`), else the sibling `<door>-<basename>` in the same
    /// directory, so a harness that asks one question through two doors
    /// reads each door's rows from its own file and the replay never has
    /// to tell them apart by row.
    static func doorPath(_ path: String, door: String?) -> String {
        guard let door, !door.isEmpty, door != defaultDoor else { return path }
        let url = URL(fileURLWithPath: path)
        return url.deletingLastPathComponent().appendingPathComponent("\(door)-\(url.lastPathComponent)").path
    }

    /// Append `lines` to the log at `path` in one write. The file is created
    /// when absent. A failure is logged once per call and swallowed.
    static func append(path: String, lines: [String]) {
        guard !lines.isEmpty else { return }
        let payload = Data((lines.joined(separator: "\n") + "\n").utf8)
        let url = URL(fileURLWithPath: path)
        do {
            if !FileManager.default.fileExists(atPath: path) {
                try Data().write(to: url)
            }
            let handle = try FileHandle(forWritingTo: url)
            defer { try? handle.close() }
            try handle.seekToEnd()
            try handle.write(contentsOf: payload)
        } catch {
            GLKLog.kit.error("RecallSignalLog: append to \(path, privacy: .public) failed: \(String(describing: error), privacy: .public)")
        }
    }

    /// The Shape lane-weight keys the query header prints, in order.
    static let laneWeightKeys: [String] = ["locus", "graph", "bm25", "hamming", "dense", "span", "cross",
                                           "fieldFit", "coOccurrence", "temporal", "preference"]

    /// Six decimals; a non-finite value prints `null` so every line stays
    /// JSON (a formula can produce no score for a row).
    static func num(_ v: Float) -> String { v.isFinite ? String(format: "%.6f", Double(v)) : "null" }
    static func opt(_ v: Float) -> String { v.isNaN ? "null" : num(v) }
    static func str(_ s: String) -> String {
        let data = (try? JSONSerialization.data(withJSONObject: [s])) ?? Data("[\"\"]".utf8)
        let text = String(decoding: data, as: UTF8.self)
        return String(text.dropFirst().dropLast())
    }
}
#endif
