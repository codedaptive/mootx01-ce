import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import Synchronization
import Testing

@Suite("Resident adapter choice")
struct ResidentAdapterChoiceTests {
    private final class Counter: Sendable {
        let calls = Mutex(0)
    }

    private static let requestID = UUID()
    private static let rows: [(ResidentAdapterChoice, String, LoRARefusal?, Int)] = [
        (.zero, "absent", nil, 0),
        (.zero, "", nil, 0),
        (.named, "absent", .adapterNotInstalled(adapter: "absent"), 1),
        (.named, "", .noAdapter(requestID: requestID), 0),
    ]

    @Test(arguments: rows)
    func adapter(_ choice: ResidentAdapterChoice, _ id: String, _ refusal: LoRARefusal?, _ calls: Int) async throws {
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        let counter = Counter()
        let cache = LoRAAdapterCache(base: base,
            manager: ModelRuntimeManager(limitBytes: .max, hostPolicy: .inline, factory: RefusingRunFactory())) { _ in
                counter.calls.withLock { $0 += 1 }
                return nil
            }
        let request = LoRAAdapterBoundRequest(requestID: Self.requestID, adapterID: id, renderedInput: Data(),
                                              maximumOutputTokens: 1, deadline: .distantFuture)
        do {
            let adapter = try await choice.adapter(for: request, base: base, cache: cache)
            #expect(refusal == nil)
            #expect(adapter.adapterID == "zero")
            #expect(adapter.rank == 0)
            #expect(adapter.installedBytes == 0)
            #expect(adapter.tensors.map(\.name) == base.adapterInputs.map(\.name))
            #expect(adapter.tensors.map(\.shape) == base.adapterInputs.map(\.shape))
            #expect(adapter.tensors.map(\.bits) == [[0, 0, 0], [0, 0]])
        } catch {
            #expect(error == refusal)
        }
        let located = counter.calls.withLock { $0 }
        #expect(located == calls)
    }
}
