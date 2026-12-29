import Foundation

extension FactFinderPackageIntegrationTests {
    struct PoolingVector: Decodable {
        struct Cases: Decodable { let cases: [Case] }
        struct Case: Decodable {
            struct Window: Decodable { let ids: [Int32]; let label_spans: [[Int]]; let separator: Int }
            struct Expected: Decodable {
                let class_token_pooling: String
                let pool: [[Float]]
                let pooled: [[Float]]
                let scores: [Float]
            }
            let name: String
            let member: String
            let window: Window
            let hidden: [[Float]]
            let text: [Float]
            let expected: Expected
        }
        let pooling: Cases
    }
}
