extension VendoredEngineVersion {
    enum LoadError: Error, Equatable, CustomStringConvertible {
        case missingDefine(name: String, file: String)
        case notAnInt32(name: String, value: String, file: String)

        var description: String {
            switch self {
            case let .missingDefine(name, file):
                "#define \(name) not found in \(file)"
            case let .notAnInt32(name, value, file):
                "#define \(name) in \(file) is \(value), not an Int32"
            }
        }
    }
}
