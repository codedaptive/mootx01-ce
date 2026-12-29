// MatrixTier+decayedCoOccurrence.swift
//
// The decayed O projection. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated implementations of every
// primitive listed in docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    /// Compute the DECAYED O projection (§8.13): replay the
    /// same capture/expunge bundles `rebuild` applies, weighting each
    /// bundle's pair contributions by sign × exp(−age·ln2/τ_O) at
    /// `nowMs`, τ_O = §6.8 co-activation (60d). Age keys off the bundle's
    /// capture HLC — the same clock `rebuild` keys O on (a bulk import
    /// stamps one HLC, so its bundles weight uniformly; harmless).
    /// FULL recompute by design — see `coOccurrenceDecayed`'s fp
    /// non-associativity note. Deterministic given (log, nowMs).
    public static func decayedCoOccurrence(
        from log: UnifiedAuditLog,
        nowMs: Int64
    ) -> [MatrixCoOccurKey: Double] {
        struct RowKey: Hashable {
            let tier: AuditTier
            let rowID: UUID
            let hlc: HLC
        }
        var bundle: [RowKey: [(String, UInt64)]] = [:]
        var valueBundle: [RowKey: [MatrixValueCoord]] = [:]
        var bundleSign: [RowKey: Double] = [:]
        for entry in log.entriesInHLCOrder() {
            switch entry.verb {
            case .capture, .expunge:
                let key = RowKey(tier: entry.tier, rowID: entry.rowID, hlc: entry.hlc)
                switch entry.afterValue {
                case .bitmap(let v):
                    bundle[key, default: []].append((entry.fieldPath, v))
                default:
                    valueBundle[key, default: []].append(
                        MatrixValueCoord(fieldPath: entry.fieldPath, value: entry.afterValue))
                }
                bundleSign[key] = entry.verb == .capture ? 1.0 : -1.0
            default:
                continue
            }
        }
        var projection: [MatrixCoOccurKey: Double] = [:]
        let tau = DecayHalfLives.coActivationSeconds
        for (key, sign) in bundleSign {
            let coords = coOccurrenceCoords(
                bitmapFields: bundle[key] ?? [],
                valueFields: valueBundle[key] ?? [])
            guard coords.count >= 2 else { continue }
            // Age is computed in Double, not Int64. Peer-supplied audit HLCs
            // are not range-bounded, and an extreme physicalTime such as
            // Int64.min would trap in integer subtraction. Double arithmetic
            // cannot trap, and max(0,·) clamps future-dated entries to zero age.
            let ageSeconds = max(0, (Double(nowMs) - Double(key.hlc.physicalTime)) / 1000.0)
            let weight = sign * exp(-ageSeconds * Double.ln2 / tau)
            for i in 0..<(coords.count - 1) {
                for j in (i + 1)..<coords.count {
                    projection[MatrixCoOccurKey(coords[i], coords[j]), default: 0] += weight
                }
            }
        }
        // Expunge can drive a cell slightly negative in fp; clamp at 0 the
        // way count cells clamp — decay only forgets, never goes negative.
        return projection.filter { $0.value > 0 }
    }
}
