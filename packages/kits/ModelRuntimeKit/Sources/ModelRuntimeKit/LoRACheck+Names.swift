extension LoRACheck {
    static func checkNames(adapter: String, expected: Set<String>, found: Set<String>) throws(LoRARefusal) {
        guard expected == found else {
            throw .tensorNamesMismatch(adapter: adapter, missing: expected.subtracting(found).sorted(),
                                       unexpected: found.subtracting(expected).sorted())
        }
    }
}
