extension MootAIProtocol {
    struct FrameHeader: Decodable {
        struct Load: Decodable {
            let descriptor: ModelPackageDescriptor.Wire
        }

        let classifierLoad: Load?
    }
}
