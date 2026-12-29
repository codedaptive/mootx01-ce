// MIHIndex.swift
//
// Binary Multi-Index Hashing: sub-linear EXACT Hamming k-NN.
//
// The whole point of MIH is that it is EXACT. The pigeonhole proposition
// (`docs/specs/RETRIEVAL_ALGORITHMS_REFERENCE_v0.1.md` §1.1) guarantees: if two codes differ
// in at most r bits total, at least one of the m bands matches within
// ⌊r/m⌋ bits. Probing each band's hash table for all substrings within
// the per-band radius and unioning the candidates yields every true
// r-neighbour — no false negatives. False positives are removed by an
// exact full-distance check via EngramLib (I-7). The result is
// bit-for-bit identical to BruteForceIndex.search on the same inputs.
//
// Purpose: MIHIndex is exact, so its results must equal BruteForceIndex on
// the same inputs. The §1.10 MIH test vectors of
// docs/specs/RETRIEVAL_ALGORITHMS_REFERENCE_v0.1.md and SYNAPSEKIT_SPEC C-14
// (top-K boundary ties on the shared fixture) pin this, and
//   MIHBruteForceGateCanonical.swift and MIHFuzzGate.swift assert MIHIndex.search
//   == BruteForceIndex.search on all §1.10 canonical vectors AND on randomised fuzz inputs across
//   seeds, n, k, and m ∈ {4,8,16,32}. BruteForceIndex is the oracle.
//   Both indexes support vectors that share an itemID but differ in
//   vectorIndex or modelID (the VectorStore UNIQUE constraint is
//   (item_id, vector_index, model_id, generation)) — each is retained
//   independently.
//
// Key invariants (`docs/specs/RETRIEVAL_ALGORITHMS_REFERENCE_v0.1.md` §1.8):
//   1. Band order 0,1,...,m−1. Fixed.
//   2. Flip-combination enumeration: colex order by ascending subset size
//      (§1.3). Only matters for trace reproducibility.
//   3. PostingList ids kept SORTED ASCENDING (§1.2 invariant). Candidate
//      streams are deterministic without relying on hash-map iteration order.
//   4. k-NN retention: retained = k codes minimising (dist, vecHash, key)
//      lexicographically, key being the full VectorRecordKey. Bounded
//      max-heap evicts by (dist DESC, vecHash DESC, key DESC).
//   5. Result order: (dist ASC, vecHash ASC, key ASC) — SPEC B-6.
//   6. Integer-only: distances are Int via EngramLib. No floats.
//   7. m is pinned config, never auto-derived (§1.6).
//
// Conformance restriction (§1.7 note): m ∈ {4,8,16,32} only. sub_bits ∈
// {64,32,16,8} guarantees each band lies within one u64 word — no
// word-straddle. The else-branch in §1.7 is unreachable for these m values.
//
// I-7: ALL Hamming distances go through EngramLib
// (which routes to SubstrateKernel). MIH does candidate generation; the
// kernel does every distance. No distance math in the MIH files: their only XORs
// build band lookup keys (MIHIndex+Bands.swift) and step colexFlipMasks.
//
// Enumeration-budget guard: see MIHIndex+KNN.swift.
//
// Thread-safety: MIHIndex is an actor. All mutation and reads are
// serialised through the actor boundary.

import Foundation
import MootProductIdentity
import EngramLib
import IntellectusLib
import OSLog

// MARK: - MIHIndex

/// Binary Multi-Index Hashing index. Sub-linear EXACT Hamming k-NN.
///
/// Implements the `DenseIndex` seam for the binary lane. Band hash
/// tables provide sub-linear candidate generation; EngramLib provides
/// exact full-distance computation on the candidate set (I-7).
///
/// The result of every `search` call is bit-for-bit identical to
/// BruteForceIndex.search on the same inputs. The tests named in the file
/// header assert it, and SYNAPSEKIT_SPEC C-14 pins it for top-K boundary ties.
///
/// Configuration:
///   - `bandCount`: number of bands m ∈ {4,8,16,32}.
///   - `maskBudget`: maximum cumulative flip-mask evaluations per query.
///     Default `nil` means `max(n, 2^20)` computed at query time. When
///     the projected enumeration would exceed the budget and the heap is
///     not yet exact, the query falls back to a full O(n) brute scan.
///     Override with a fixed Int for testing (e.g. pass 1 to force
///     immediate fallback on any non-trivial query).
///
/// Thread-safety: actor. All state is actor-isolated.
public actor MIHIndex: DenseIndex {

    // MARK: - Configuration (nonisolated — safe to read without hopping)

    /// Number of bands m. Pinned at construction.
    public nonisolated let m: UInt32

    /// Bits per band: 256 / m.
    public nonisolated let subBits: UInt32

    /// Maximum cumulative flip-mask count per query.
    ///
    /// `nil` means compute dynamically as max(n, 1<<20) each query.
    /// A fixed value overrides the dynamic formula — useful in tests
    /// that need deterministic fallback thresholds regardless of n.
    /// The formula is integer-only, so every run falls back at the same radius
    /// (the bounded MIH enumeration budget).
    public nonisolated let fixedMaskBudget: Int?

    // MARK: - DenseIndex protocol requirement

    public nonisolated let kind: IndexKind = .mih

    // MARK: - Actor-isolated state

    /// m substring hash tables, one per band. Index t = band t.
    var tables: [SubstringTable]

    /// Full 256-bit codes keyed by VectorRecordKey, for exact full-distance
    /// re-check.
    ///
    /// MIH uses this for the candidate verification step (I-7: every distance
    /// through EngramLib). The key is the full VectorRecordKey — NOT just
    /// itemID. Using the full key means two distinct vectors that share the
    /// same itemID but differ in vectorIndex or modelID each get their own
    /// entry. This is required because the VectorStore schema's UNIQUE
    /// constraint is (item_id, vector_index, model_id, generation), and a
    /// search must return all live vectors, not just the first one per itemID.
    ///
    /// Storage is by SLOT: a record gets the next integer slot when it is
    /// inserted, and the slot arrays below hold its key, its code and its
    /// content hash. `slotOf` maps a live key back to its slot for upsert
    /// and removal. A removed record's slot is left in place (its postings
    /// are dropped, so no query reaches it) and `liveCount` is the number
    /// of records a search can return; a re-added key takes a fresh slot.
    var slotKeys: [VectorRecordKey] = []
    var slotCodes: [Engram] = []
    /// FNV-1a of the code's wire bytes, the heap's tie key (§1.8 rule 4),
    /// computed once per record instead of once per candidate visit.
    var slotHashes: [UInt64] = []
    var slotOf: [VectorRecordKey: Int32] = [:]
    var liveCount = 0

    // MARK: - Init

    /// Create an empty MIH index with the given band count.
    ///
    /// `bandCount` must be in {4,8,16,32} to satisfy the §1.7
    /// conformance restriction. The enum enforces this statically.
    ///
    /// `maskBudget`: override the automatic `max(n, 2^20)` budget with
    /// a fixed value. Pass `nil` for the default adaptive policy.
    /// The default is `nil`; the `VectorStore` callers leave it nil.
    public init(bandCount: MIHBandCount, maskBudget: Int? = nil) {
        self.m               = bandCount.rawValue
        self.subBits         = bandCount.subBits
        self.fixedMaskBudget = maskBudget
        self.tables          = Array(repeating: SubstringTable(), count: Int(bandCount.rawValue))
    }
}
