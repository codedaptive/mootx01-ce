// datasetSignatureTopKCount.swift
//
// The tier-2 sketch size of the dataset signatures; the design is in the
// header of datasetSignatureSampleSize.swift.

/// Number of most-frequent values included in each column's tier-2 sketch.
///
/// Top-K values are derived from `sampledRows` (not a separate query) and
/// sorted by canonical byte representation ascending for determinism. K is
/// part of the column preimage, so changing it changes column signatures.
public let datasetSignatureTopKCount: Int = 20
