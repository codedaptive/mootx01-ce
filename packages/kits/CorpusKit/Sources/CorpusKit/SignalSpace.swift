// SignalSpace.swift
//
// The identity of one stored signal space: model, generation, representation, dimensions, preparation.

import Foundation

public struct SignalSpace: Codable, Sendable, Equatable {
    public let modelID: String
    public let generation: String
    public let representationID: String
    public let dimensions: Int
    public let preparationID: String
    enum CodingKeys: String, CodingKey {
        case modelID = "modelId", generation, representationID = "representationId", dimensions, preparationID = "preparationId"
    }
    public init(modelID: String, generation: String, representationID: String, dimensions: Int, preparationID: String) {
        self.modelID = modelID; self.generation = generation; self.representationID = representationID
        self.dimensions = dimensions; self.preparationID = preparationID
    }
}
