import Foundation

extension ModelPackageDescriptor {
    public static func decodeJSON(_ data: Data) throws -> ModelPackageDescriptor {
        try JSONDecoder().decode(
            Self.self, from: DescriptorWholeNumberPrepass.canonicalize(data, descriptorAt: []))
    }
}
