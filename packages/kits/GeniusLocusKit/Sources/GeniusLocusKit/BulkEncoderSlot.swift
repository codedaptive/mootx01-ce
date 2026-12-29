// BulkEncoderSlot.swift — GeniusLocusKit

import CorpusKit
import FactExtractionKit
import Foundation


/// The bulk pair scorer or the load shared by requests for it.
enum BulkEncoderSlot<Encoder: Sendable>: Sendable {
    /// The load, started on the first bulk request.
    case loading(Task<Encoder?, Never>)
    /// The loaded encoder.
    case loaded(Encoder)
}
