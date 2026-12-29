import Foundation

extension LoRAAdapter {
    public static func load(directory: URL, base: LoRABaseManifest) throws(LoRARefusal) -> LoRAAdapter {
        let package = directory.lastPathComponent
        let record: InstalledModelPackage?
        do {
            record = try InstalledModelPackage.read(directory: directory)
        } catch { throw .malformedManifest(adapter: package, reason: "install record: \(error)") }
        guard let record else { throw .adapterNotInstalled(adapter: package) }
        do {
            try record.verify(directory: directory)
        } catch { throw .malformedManifest(adapter: package, reason: "install record: \(error)") }
        for name in [LoRAAdapterManifest.fileName, LoRATensorFile.fileName] where !record.files.contains(where: { $0.path == name }) {
            throw .malformedManifest(adapter: package, reason: "\(name) is not listed in the install record")
        }
        let manifestData: Data
        do { manifestData = try Data(contentsOf: directory.appendingPathComponent(LoRAAdapterManifest.fileName)) }
        catch { throw .malformedManifest(adapter: package, reason: error.localizedDescription) }
        let manifest = try LoRAAdapterManifest(data: manifestData, package: package)
        try LoRACheck.check(manifest, against: base)

        let adapter = manifest.adapterID
        let tensorData: Data
        do { tensorData = try Data(contentsOf: directory.appendingPathComponent(LoRATensorFile.fileName)) }
        catch { throw .malformedTensorFile(adapter: adapter, reason: error.localizedDescription) }
        let file = try LoRATensorFile(data: tensorData, adapter: adapter)
        try LoRACheck.checkTensorFile(file, against: manifest)

        var tensors: [LoRATensor] = []
        for case let (input, tensor?) in base.adapterInputs.map({ ($0, file.tensors[$0.name]) }) {
            tensors.append(input.role == .a ? tensor : LoRATensor(name: tensor.name, shape: tensor.shape,
                bits: LoRAScale.scaled(tensor.bits, alpha: manifest.alpha, rank: manifest.rank)))
        }

        return LoRAAdapter(adapterID: adapter, rank: manifest.rank, alpha: manifest.alpha,
            templates: manifest.templates, tensors: tensors,
            installedBytes: LoRABaseCharge.installedBytes(record))
    }
}
