extension ModelAsset {
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.init(
            name: try container.decode(String.self, forKey: .name),
            path: try container.decode(String.self, forKey: .path),
            sha256: try container.decode(String.self, forKey: .sha256),
            bytes: try DescriptorWholeNumber.decode(from: container, forKey: .bytes)
        )
    }
}
