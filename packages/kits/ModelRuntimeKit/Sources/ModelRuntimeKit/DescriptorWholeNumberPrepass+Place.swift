extension DescriptorWholeNumberPrepass {
    enum Place: Equatable {
        case ancestor(remaining: ArraySlice<String>)
        case assets
        case asset
        case wholeNumber(field: String)

        func member(_ key: String) -> Place? {
            switch self {
            case .ancestor(let remaining):
                guard let next = remaining.first else { return Self.descriptorMember(key) }
                return key == next ? .ancestor(remaining: remaining.dropFirst()) : nil
            case .asset:
                return key == ModelAsset.CodingKeys.bytes.rawValue ? .wholeNumber(field: "assets.bytes") : nil
            case .assets, .wholeNumber:
                return nil
            }
        }

        var element: Place? { self == .assets ? .asset : nil }

        private static func descriptorMember(_ key: String) -> Place? {
            guard let field = ModelPackageDescriptor.CodingKeys(rawValue: key) else { return nil }
            switch field {
            case .inputLimit, .outputLimit, .installedBytes, .estimatedPeakBytes:
                return .wholeNumber(field: key)
            case .assets:
                return .assets
            default:
                return nil
            }
        }
    }
}
