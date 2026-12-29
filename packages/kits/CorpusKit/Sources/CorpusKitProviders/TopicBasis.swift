import Foundation

// The serialized basis the store writes and reads; internal because the
// store's build, currency and query files all read it.
struct TopicBasis: Codable {
    let membershipRevision: String
    let vocabulary: [String]
    let termsByTopic: [[Float]]
    let members: [TopicMember]
    let chests: [TopicChest]
}
