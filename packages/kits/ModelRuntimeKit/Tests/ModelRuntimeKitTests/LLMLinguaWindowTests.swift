#if (os(macOS) || os(iOS)) && canImport(CoreAI)
import Foundation
import Testing
import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

extension LLMLinguaCoreAIBackendTests {
    @Test func mbertWindowPadsRightWithZero() throws {
        let ids: [Int] = [101, 7, 8, 102]
        let input: [String: Any] = ["ids": ids]
        let window = try LLMLinguaWindow(input: input, isXLM: false)
        let active: [Int] = window.active
        #expect(active == [101, 7, 8, 102])
        let paddedIDs: [Int32] = window.paddedIDs
        #expect(paddedIDs.count == 512)
        let paddedPrefix: [Int32] = Array(paddedIDs.prefix(4))
        #expect(paddedPrefix == [101, 7, 8, 102])
        #expect(paddedIDs.dropFirst(4).allSatisfy { (id: Int32) -> Bool in id == 0 })
        let mask: [Float16] = window.mask(Float16.self)
        #expect(mask.count == 512)
        let maskPrefix: [Float16] = Array(mask.prefix(4))
        #expect(maskPrefix == [1, 1, 1, 1])
        #expect(mask.dropFirst(4).allSatisfy { (bit: Float16) -> Bool in bit == 0 })
        let maskSum: Int32 = window.mask(Int32.self).reduce(0, +)
        #expect(maskSum == 4)
    }

    @Test func xlmWindowUsesOwnBoundaryAndPadIDs() throws {
        let window = try LLMLinguaWindow(input: ["input_ids": [0, 250_000, 2, 1, 1],
                                                 "attention_mask": [1, 1, 1, 0, 0]], isXLM: true)
        #expect(window.active == [0, 250_000, 2])
        #expect(window.paddedIDs.count == 512)
        #expect(window.paddedIDs.dropFirst(3).allSatisfy { $0 == 1 })
    }

    @Test func windowRejectsABIViolations() {
        let bad: [([String: Any], Bool)] = [
            (["ids": [101]], false),                                         // shorter than two
            (["ids": [101] + Array(repeating: 5, count: 511) + [102]], false), // longer than 512
            (["ids": [7, 8, 102]], false),                                   // no [CLS]
            (["ids": [101, 7, 8]], false),                                   // no [SEP] and not truncated
            (["ids": [101, 119_647, 102]], false),                           // first id past the mBERT bound (base plus 100 aliases)
            (["ids": [101, 7, 102, 9], "attention_mask": [1, 1, 1, 0]], false), // non-pad id after the mask
            (["ids": [101, 7, 102, 0], "attention_mask": [1, 0, 1, 0]], false), // hole in the mask
            (["ids": [101, 7, 102], "truncated_eos": true], false),          // truncated but not full length
            (["ids": [0, 250_102, 2]], true),
            (["ids": [3, 7, 3]], true),
            (["ids": [0, 7, 2, 3], "attention_mask": [1, 1, 1, 0]], true),
        ]
        for (input, isXLM) in bad {
            #expect(throws: RuntimeFailure.self) { try LLMLinguaWindow(input: input, isXLM: isXLM) }
        }
    }

    @Test func truncatedFullWindowNeedsNoSeparator() throws {
        let ids = [101] + Array(repeating: 5, count: 511)
        let window = try LLMLinguaWindow(input: ["ids": ids, "truncated_eos": true], isXLM: false)
        #expect(window.active.count == 512)
    }
}
#endif
