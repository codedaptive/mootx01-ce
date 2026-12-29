import Foundation

// One chest record in the serialized topic basis (TopicBasis.swift).
struct TopicChest: Codable { let id: String; let members: [String]; let vector: [Float] }
