import Foundation

struct TopicMember: Codable {
    let id: String; let chestID: String; let revision: Int64; let digest: String
    let state: Int64?; let tier: Int64?
}
