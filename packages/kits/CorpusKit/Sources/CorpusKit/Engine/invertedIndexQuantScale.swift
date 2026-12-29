// invertedIndexQuantScale.swift
//
// The pinned quantization scale of the sparse lane (QUANT_SCALE).

/// Pinned constant from the retrieval algorithms reference §2.2.
/// All float weights are quantized to Int32 via: round_half_even(w * QUANT_SCALE).
public let invertedIndexQuantScale: Int32 = 100
