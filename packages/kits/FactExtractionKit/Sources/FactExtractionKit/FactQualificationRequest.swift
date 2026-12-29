import Foundation

public struct FactQualificationRequest: Sendable, Equatable {
    public let source: ShapedFactRequest
    public let packageID: String
    public let providerRecipeID: String
    public let taskRecipeID: String
    public let catalogVersion: Int
    public let catalogDigest: String

    public init(source: ShapedFactRequest, packageID: String, providerRecipeID: String,
                taskRecipeID: String, catalogVersion: Int = FactShapeCatalog.version,
                catalogDigest: String = FactShapeCatalog.digest) {
        self.source = source; self.packageID = packageID
        self.providerRecipeID = providerRecipeID; self.taskRecipeID = taskRecipeID
        self.catalogVersion = catalogVersion; self.catalogDigest = catalogDigest
    }

    public var labels: [FactQualificationLabel] {
        let requested = Set(source.shapeIDs)
        return FactShapeCatalog.shapes.filter { requested.contains($0.id) }
            .map { .init(id: $0.id, text: $0.criterion) }
    }

    public var inputIdentity: String {
        var bytes: [UInt8] = []
        func append(_ value: String) {
            let raw = Array(value.utf8)
            bytes += Array(String(raw.count).utf8) + [58] + raw
        }
        append(source.sourceRevision.estateID); append(source.sourceRevision.sourceID)
        append(source.sourceRevision.contentDigest); append(source.sourceRevision.contextRevision)
        append(source.request.sourceID); append(source.request.sourceDigest)
        append(source.request.sourceText); append(source.catalogID)
        append(source.languageHint ?? "")
        append(source.attribution ?? ""); append(source.sourceContext ?? "")
        append(String(source.request.maximumFacts))
        append(String(source.workBudget.maximumInputTokens))
        append(String(source.workBudget.maximumChunks))
        append(String(source.workBudget.maximumFacts))
        append(source.workBudget.deadlineUnixMilliseconds.map(String.init) ?? "")
        append(packageID)
        append(providerRecipeID); append(taskRecipeID)
        append(String(catalogVersion)); append(catalogDigest)
        for label in labels { append(label.id); append(label.text) }
        for span in source.request.eligibleSourceSpans {
            append("\(span.start):\(span.end):\(span.startUTF8Byte):\(span.endUTF8Byte)")
        }
        var hash: UInt64 = 0xcbf29ce484222325
        for byte in bytes { hash = (hash ^ UInt64(byte)) &* 0x100000001b3 }
        return String(format: "%016llx", hash)
    }
}
