public enum LoRAFeed {
    public static func bind(_ adapter: LoRAAdapter, base: LoRABaseManifest,
                            stepInputs: [String]) throws(LoRARefusal) -> [LoRATensor] {
        let names = base.adapterInputs.map(\.name)
        let expected = Set(names)
        if let conflict = stepInputs.first(where: expected.contains) {
            throw .adapterInputInStep(input: conflict)
        }
        let found = adapter.tensors.map(\.name)
        guard names == found else {
            try LoRACheck.checkNames(adapter: adapter.adapterID, expected: expected, found: Set(found))
            throw .malformedManifest(adapter: adapter.adapterID, reason: "tensors are not in feed order")
        }
        for (input, tensor) in zip(base.adapterInputs, adapter.tensors) where input.shape != tensor.shape {
            throw .shapeMismatch(adapter: adapter.adapterID, tensor: input.name,
                                 expected: input.shape, found: tensor.shape)
        }
        return adapter.tensors
    }
}
