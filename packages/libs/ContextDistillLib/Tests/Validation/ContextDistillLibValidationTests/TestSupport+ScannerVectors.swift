// Scanner vector model and per-bed loading for the scanner validation tests (format: ScannerValidationTests.swift).

import Testing
@testable import ContextDistillLib
import Foundation

// MARK: - Vector model

struct ScannerVector: Sendable {
    let drawerID: String
    let bed: String
    let sourceSHA256: String
    let originalTokensEst: Int
    let enrichmentTrailer: String          // from JSONL (absent in JSON)
    let trailerBody: String                // from split_enrichment.body in JSON
    let trailerTrailer: String             // from split_enrichment.trailer in JSON
    let original: String                   // from JSONL
}

// MARK: - Vector loading

// The JSON root is parsed once; each bed's text fields are paired with JSONL on first use.
// Its match tuples are converted only when a scanner test first asks for them.
/// Holds immutable JSONSerialization graphs shared by the text and match loaders.
struct ScannerRows: @unchecked Sendable {
    let byBed: [String: [[String: Any]]]
}

let scannerRows: ScannerRows = {
    // ── Step 1: Parse the shared JSON, including raw matches. ──
    guard let url = Bundle.module.url(
        forResource: "scanner-vectors-v22",
        withExtension: "json",
        subdirectory: "Vectors"
    ) else {
        preconditionFailure("Missing scanner-vectors-v22.json in Vectors/")
    }
    let data: Data
    do { data = try Data(contentsOf: url) }
    catch { preconditionFailure("Cannot read scanner-vectors-v22.json: \(error)") }

    guard let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
          let rowsAny = root["rows"] as? [[String: Any]]
    else { preconditionFailure("Bad JSON structure in scanner-vectors-v22.json") }

    return ScannerRows(byBed: Dictionary(grouping: rowsAny) { row in
        (row["bed"] as? String) ?? "<unknown>"
    })
}()

func makeScannerVectors(bed: String) -> [ScannerVector] {
    // ── Step 2: Load originals and enrichment_trailer from this JSONL bed. ──
    // drawerID → (original, enrichment_trailer)
    var byDrawerID: [String: (orig: String, trailer: String)] = [:]
    if let bedURL = Bundle.module.url(
        forResource: "\(bed)-intent-span-v22",
        withExtension: "jsonl",
        subdirectory: "Vectors"
    ),
       let raw = try? String(contentsOf: bedURL, encoding: .utf8) {
        for line in raw.components(separatedBy: "\n") {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            guard !trimmed.isEmpty,
                  let d = trimmed.data(using: .utf8),
                  let obj = try? JSONSerialization.jsonObject(with: d) as? [String: Any],
                  let orig = obj["original"] as? String,
                  let drawer = obj["drawer_id"] as? String
            else { continue }
            let enrTrailer = (obj["enrichment_trailer"] as? String) ?? ""
            byDrawerID[drawer] = (orig: orig, trailer: enrTrailer)
        }
    }

    // ── Step 3: Parse this bed's JSON rows into ScannerVectors. ──
    return (scannerRows.byBed[bed] ?? []).map { row in
        let drawerID   = (row["drawer_id"]           as? String) ?? "<unknown>"
        let bed        = (row["bed"]                 as? String) ?? "<unknown>"
        let sha256     = (row["source_sha256"]        as? String) ?? ""
        let tokEst     = (row["original_tokens_est"] as? Int)    ?? 0

        // split_enrichment is the oracle output for splitEnrichment(p23).
        let split      = row["split_enrichment"]     as? [String: Any]
        let splitBody  = (split?["body"]             as? String) ?? ""
        let splitTrailer = (split?["trailer"]        as? String) ?? ""

        let pair = byDrawerID[drawerID]
        return ScannerVector(
            drawerID: drawerID,
            bed: bed,
            sourceSHA256: sha256,
            originalTokensEst: tokEst,
            enrichmentTrailer: pair?.trailer ?? "",
            trailerBody: splitBody,
            trailerTrailer: splitTrailer,
            original: pair?.orig ?? ""
        )
    }
}

let scannerVectorsDebug7 = makeScannerVectors(bed: "debug7")
let scannerVectorsSample30 = makeScannerVectors(bed: "sample30")
let scannerVectorsLocomo = makeScannerVectors(bed: "locomo")
let scannerVectorsBlind200 = makeScannerVectors(bed: "blind200")

func loadScannerVectors(bed: String) -> [ScannerVector] {
    switch bed {
    case "debug7": return scannerVectorsDebug7
    case "sample30": return scannerVectorsSample30
    case "locomo": return scannerVectorsLocomo
    case "blind200": return scannerVectorsBlind200
    default: preconditionFailure("Unknown scanner vector bed: \(bed)")
    }
}
