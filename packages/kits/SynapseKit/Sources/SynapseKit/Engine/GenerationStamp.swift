import Foundation

/// The serving-generation registry a sidecar was built under: `model_id` to
/// `serving_generation`, one entry per `vector_generations` row. Empty when no
/// model has ever swapped generations.
public typealias GenerationStamp = [String: Int64]
