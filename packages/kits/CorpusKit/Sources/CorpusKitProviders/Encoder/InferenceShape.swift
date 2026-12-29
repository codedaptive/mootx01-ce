// InferenceShape.swift
//
// The fixed shapes both Core AI seams pad their `[B, L]` inputs onto
// (ADR-028 E3); the plan that cuts a batch into chunks of them is
// `ShapeLadder.swift`.
//
// Core AI specialises a program per distinct input shape and keeps every
// specialisation for the life of the model. On the Neural Engine each new
// shape is a compile, and the program pool is finite: measured on an M5 Max
// with the Arctic span asset, the 86th distinct `[64, L]` shape failed
// program creation (appleneuralengine code 54) and every batch after ran on
// the CPU instead, one thread, while the retained programs took the process
// to 44 GB. Padding each chunk to its own longest text made nearly every
// batch a new shape.
//
// So an asset carries one static entrypoint per shape, named
// `r<rows>_l<length>` (with the export's prefix in front, `embed_` or
// `encode_`, for the two assets of a two-asset export; `ShapeLadder.prefix`),
// over one shared copy of the fp16 weights, and a chunk
// runs on the smallest shape that holds it (shortest length first, then
// fewest rows). The shape set is the export's
// (`tools/encoder-models/export-coreai.py`, recorded in the model manifest
// as `ext.coreai_export.shapes`); the seams read it from the loaded asset's
// function names, so no shape size is written in this kit. The product
// ships six shapes per encoder: 1×32 and 1×64 for queries, 64×128 for the
// span drain's chunks, 16×128 and 16×256 for rerank batches, and 1×512 for
// anything longer, one input at a time. Each shape is a compile at a
// binary's first load (about 80 s for the six Arctic shapes), so the set is
// kept small.
//
// The pooled vectors do not depend on the shape: the attention mask zeroes
// every pad position, a padded row is all mask zeros and is dropped before
// the results are returned, and the export verifies that an all-pad row
// stays finite.

import CorpusKit

/// One static entrypoint shape of a Core AI encoder asset: `rows` inputs of
/// `length` token positions.
struct InferenceShape: Hashable, Sendable, CustomStringConvertible {
    let rows: Int
    let length: Int

    /// This shape's `r<rows>_l<length>` name, without the asset's function prefix
    /// (`ShapeLadder.entrypointName(for:)` adds it).
    var entrypointName: String { "r\(rows)_l\(length)" }

    /// The positions an inference on this shape computes: its buffer size.
    var cells: Int { rows * length }

    var description: String { "\(rows)×\(length)" }

    /// The shape an entrypoint name of the export's form denotes, or nil
    /// for any other function name.
    init?(entrypointName name: String) {
        guard name.hasPrefix("r"), let underscore = name.firstIndex(of: "_"),
              name[name.index(after: underscore)...].hasPrefix("l"),
              let rows = Int(name[name.index(after: name.startIndex)..<underscore]),
              let length = Int(name[name.index(underscore, offsetBy: 2)...]),
              rows > 0, length > 0 else {
            return nil
        }
        self.init(rows: rows, length: length)
    }

    init(rows: Int, length: Int) {
        self.rows = rows
        self.length = length
    }
}
