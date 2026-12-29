public enum AdapterAssignmentCause: String, Codable, Hashable, Sendable {
    case tie
    case noEvidence = "no_evidence"
    case noPositives = "no_positives"
}
