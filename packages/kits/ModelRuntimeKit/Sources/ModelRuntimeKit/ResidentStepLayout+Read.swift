extension ResidentStepLayout {
    public static func read(_ base: LoRABaseManifest, graphs: [[LoRAGraphInput]], requiringPresent: Bool,
                            extendTokenShape: [Int]?) throws(RuntimeFailure) -> ResidentStepLayout {
        guard let shape = graphs.first?.first(where: { $0.name == stateNames[0] })?.shape,
              shape.count == 5, shape.allSatisfy({ $0 > 0 }),
              shape[0] == Set(base.adapterInputs.map(\.layer)).count else { throw .assetMismatch }
        if let extendTokenShape, (extendTokenShape.last ?? 0) <= 0 { throw .assetMismatch }

        var required = Set(stateNames)
        if requiringPresent { required.formUnion(stateNames.map { presentPrefix + $0 }) }
        for graph in graphs {
            var missing = required
            for tensor in graph where required.contains(tensor.name) {
                guard tensor.isFloat16, tensor.shape == shape else { throw .assetMismatch }
                missing.remove(tensor.name)
            }
            guard missing.isEmpty else { throw .assetMismatch }
        }
        return try ResidentStepLayout(names: stateNames, shape: shape, elementType: LoRAInputSpec.float16,
                                      extendChunkLength: extendTokenShape?.last)
    }
}
