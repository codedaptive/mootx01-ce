import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

public enum GliclassSelectorFixture {
    public static func request(labels: [String], text: String) -> ClassificationRequest {
        ClassificationRequest(requestID: UUID(), text: text,
            labels: labels.enumerated().map { RuntimeLabel(id: "l\($0.offset)", text: $0.element) },
            multiLabel: true, taskRecipe: "test", limit: max(labels.count, 1), deadline: .distantFuture)
    }

    public static let fourteenLabels = GliclassRuntimeShape(labelCapacity: 14, sequenceLength: 1024, temperature: 1,
                                                            classTokenPooling: .average)
}
