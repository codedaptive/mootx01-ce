// MatrixTier+applyCaptureEntries.swift
//
// The in-place F/O/C replay of audit entries. The matrix tier and its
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
    /// Apply capture/expunge/withdraw entries to `tier`'s F/O/C state in HLC
    /// order, IN PLACE on the passed tier.
    ///
    /// Shared by `rebuild` (fresh tier, all entries) and `incrementalUpdate`
    /// (loaded snapshot, only entries past the cursor). Operating in place on the
    /// existing tier is the load-bearing correctness point for incremental: an
    /// expunge/withdraw of a row captured BEFORE the snapshot lands its `-1` on
    /// the existing `+1`. A delta-rebuild-then-merge would lose that decrement —
    /// `liveRowCount` clamps at 0 and a fresh delta tier never saw the original
    /// capture — silently drifting F/O/liveRowCount.
    ///
    /// Bitmap captures are grouped per (tier, rowID, hlc) so the co-occurrence
    /// walk over one capture sees all of that row's fingerprint fields together
    /// (the audit log lays them out as one entry per fieldPath).
    static func applyCaptureEntries(
        into tier: inout MatrixTier,
        entries: [UnifiedAuditEntry]
    ) {
        struct RowKey: Hashable {
            let tier: AuditTier
            let rowID: UUID
            let hlc: HLC
        }
        // Bundle a row's same-HLC capture/expunge fields together (bitmap +
        // value) so the co-occurrence walk sees the whole fingerprint at once.
        var bundle: [RowKey: [(String, UInt64)]] = [:]
        var valueBundle: [RowKey: [MatrixValueCoord]] = [:]
        var bundleSign: [RowKey: Int64] = [:]
        var bundleOrder: [RowKey] = []   // first-seen order, for stable equal-HLC apply
        var withdrawHLCs: [HLC] = []

        for entry in entries {
            switch entry.verb {
            case .capture, .expunge:
                let key = RowKey(tier: entry.tier, rowID: entry.rowID, hlc: entry.hlc)
                if bundle[key] == nil && valueBundle[key] == nil {
                    bundleOrder.append(key)
                }
                switch entry.afterValue {
                case .bitmap(let v):
                    bundle[key, default: []].append((entry.fieldPath, v))
                default:
                    valueBundle[key, default: []].append(
                        MatrixValueCoord(fieldPath: entry.fieldPath, value: entry.afterValue))
                }
                bundleSign[key] = entry.verb == .capture ? 1 : -1
            case .withdraw:
                // Withdraw is a soft tombstone: it decrements liveRowCount without
                // touching F/O. Collected here and applied in HLC order below — it
                // MUST run AFTER the captures that precede it (so the count it
                // decrements already includes those rows) and it advances lastHLC
                // (the incremental-hydration cursor is the max applied-entry HLC).
                withdrawHLCs.append(entry.hlc)
            default:
                continue
            }
        }

        // Apply all events in strict HLC order. A row is always captured before it
        // is expunged or withdrawn, so the running count never goes negative and
        // the defensive clamp in `applyCapture` never fires. Applying decrements
        // while the count is still zero would clamp them away. F/O are additive, so
        // their counts are order-independent. Only the count and the clamp depend
        // on order. At equal HLC, capture and expunge bundles apply before
        // withdraws (the natural capture→withdraw order).
        enum Event { case bundle(RowKey); case withdraw(HLC) }
        var events: [(hlc: HLC, tie: Int, ev: Event)] = []
        events.reserveCapacity(bundleOrder.count + withdrawHLCs.count)
        for (i, key) in bundleOrder.enumerated() {
            events.append((key.hlc, i, .bundle(key)))
        }
        let withdrawTieBase = bundleOrder.count
        for (j, h) in withdrawHLCs.enumerated() {
            events.append((h, withdrawTieBase + j, .withdraw(h)))
        }
        events.sort { a, b in a.hlc != b.hlc ? a.hlc < b.hlc : a.tie < b.tie }

        for e in events {
            switch e.ev {
            case .bundle(let key):
                tier.applyCapture(
                    bitmapFields: bundle[key] ?? [],
                    valueFields: valueBundle[key] ?? [],
                    hlc: key.hlc,
                    delta: bundleSign[key] ?? 1)
            case .withdraw(let h):
                tier.liveRowCount = max(0, tier.liveRowCount - 1)
                if h > tier.lastHLC { tier.lastHLC = h }
            }
        }
    }
}
