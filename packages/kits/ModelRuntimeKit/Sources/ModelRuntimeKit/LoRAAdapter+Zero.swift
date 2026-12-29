extension LoRAAdapter {
    public static func zero(base: LoRABaseManifest) -> LoRAAdapter {
        LoRAAdapter(adapterID: "zero", rank: 0, alpha: 0, templates: [],
            tensors: base.adapterInputs.map {
                LoRATensor(name: $0.name, shape: $0.shape, bits: Array(repeating: 0, count: LoRAElementCount.of($0.shape) ?? 0))
            }, installedBytes: 0)
    }
}
