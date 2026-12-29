// basisFormatVersion.swift
//
// Shared little-endian binary codec for distributional-provider basis
// serialization. One definition, used by both
// stateful providers (RandomIndexing, LSA). This is
// PROVIDER-FORMAT code, not a math primitive — it lives in
// CorpusKitProviders, never in the substrate. This file holds the byte-format
// documentation and `basisFormatVersion`; the codec's types are
// BasisWriter.swift and BasisReader.swift.
//
// ## Why a hand-rolled binary codec rather than Codable/JSON
//
// The format is the CROSS-PORT CONTRACT: identical trained state on
// Swift and Rust MUST produce byte-identical blobs. JSON float encoding,
// key ordering, and whitespace are not guaranteed identical across the
// two language ecosystems. A fixed little-endian binary layout with
// explicit sorted-key map ordering removes every source of ambiguity:
// the byte stream is a pure function of the logical state.
//
// ## Byte format (the cross-port contract)
//
//   - Endianness: LITTLE-ENDIAN throughout, no exceptions.
//   - Integers: UInt32 → 4 bytes LE; UInt64 → 8 bytes LE.
//   - Float32:  IEEE-754 bit pattern (Float.bitPattern) → UInt32 → 4 bytes LE.
//   - Float64:  IEEE-754 bit pattern (Double.bitPattern) → UInt64 → 8 bytes LE.
//   - String:   UInt32 LE byte-length prefix, then that many UTF-8 bytes.
//   - [Float]:  UInt32 LE element count, then count × (Float32 = 4 bytes).
//   - [[Float]] (matrix): UInt32 LE row count, then each row as a [Float].
//   - Map<String,*> (values: [Float], UInt32, or Float32): UInt32 LE entry
//     count, then entries emitted in
//     LEXICOGRAPHICALLY ASCENDING order of the key's UTF-8 bytes. Sorting
//     is what makes Swift and Rust emit identical bytes for the same map
//     (HashMap/Dictionary iteration order is unspecified on both ports).
//
// Each provider blob is framed as:
//   MAGIC (4 ASCII bytes, provider-specific) | FORMAT_VERSION (1 byte) | payload
//
// The magic + version live at the FRONT so a reader can detect and
// version a persisted basis without parsing the payload. An unknown
// version or a truncated blob is rejected with a structured
// CorpusKitError.decodingFailure — never a force-unwrap crash.

import Foundation
import CorpusKit

// MARK: - Format version

/// Current basis-blob format version, shared by every provider's basis AND
/// counts frame. Bumped only when the byte layout of any provider's payload
/// changes incompatibly.
///
/// Version 2 layout: the distributional pooling fit travels in the blob. RI
/// and PPMI bases carry an IDF table (String→Float32 map) and a corpus-mean
/// direction ([Float]); the NMF basis carries reduced-column IDF weights and
/// a corpus-mean direction; RI and PPMI counts carry the document count and
/// per-term document frequencies the fit is derived from. LSA's payload has
/// no fit fields; it shares the version byte because the constant is one per
/// codec.
///
/// A reader that meets any other version throws
/// `CorpusKitError.decodingFailure` naming both versions. The open path
/// (`Corpus.resolveProvider`) compares the persisted frame against the
/// frame the current provider writes and treats a mismatch as "no basis"
/// so the estate retrains instead of serving vectors pooled under another
/// scheme.
public let basisFormatVersion: UInt8 = 2
