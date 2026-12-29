import Testing

extension SuiteTrait where Self == ProcessQuiet {
    static func processQuiet(_ mode: ProcessQuiet.Mode) -> Self {
        ProcessQuiet(mode: mode)
    }
}
