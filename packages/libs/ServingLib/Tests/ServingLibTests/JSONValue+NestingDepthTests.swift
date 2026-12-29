import Dispatch
import Foundation
import Testing
import ServingLib

@Suite("JSON nesting depth")
struct JSONValueNestingDepthTests {
    @Test func aNestingOf127ContainersIsAccepted() throws {
        let arrays = String(repeating: "[", count: 127) + String(repeating: "]", count: 127)
        var value = try JSONValue.parse(Data(arrays.utf8))
        for _ in 0..<126 {
            let children = try #require(value.arrayValue)
            #expect(children.count == 1)
            value = try #require(children.first)
        }
        #expect(value == .array([]))

        let mixed = String(repeating: "{\"a\":", count: 126) + "[]" + String(repeating: "}", count: 126)
        value = try JSONValue.parse(Data(mixed.utf8))
        for _ in 0..<126 {
            value = try #require(value.objectValue?["a"])
        }
        #expect(value == .array([]))
    }

    @Test func aNestingOf128ContainersIsRefused() {
        let arrays = String(repeating: "[", count: 128) + String(repeating: "]", count: 128)
        let mixed = String(repeating: "{\"a\":[", count: 64) + String(repeating: "]}", count: 64)
        for text in [arrays, mixed] {
            do {
                _ = try JSONValue.parse(Data(text.utf8))
                Issue.record("128 containers must be refused")
            } catch {
                #expect(String(describing: error) == "nestingTooDeep(deepestAccepted: 127)")
            }
        }
    }

    @Test(arguments: ["deep first", "deep second"], [127, 128])
    func repeatedKeyDeepValuesAreRefused(order: String, arrayCount: Int) {
        let nested = String(repeating: "[", count: arrayCount) + String(repeating: "]", count: arrayCount)
        let text = order == "deep first" ? "{\"a\":" + nested + ",\"a\":1}" : "{\"a\":1,\"a\":" + nested + "}"
        #expect(throws: JSONValueError.nestingTooDeep(deepestAccepted: 127)) {
            try JSONValue.parse(Data(text.utf8))
        }
    }

    @Test func aBodyOf500kOpenBracketsIsRefused() {
        let data = Data(repeating: 0x5B, count: 500_000)
        let error = errorFromParseOnSmallStack(data)
        #expect(error as? JSONValueError == .nestingTooDeep(deepestAccepted: 127))
    }

    @Test func aBalanced500kNestingIsRefused() {
        var data = Data(repeating: 0x5B, count: 500_000)
        data.append(Data(repeating: 0x5D, count: 500_000))
        let error = errorFromParseOnSmallStack(data)
        #expect(error as? JSONValueError == .nestingTooDeep(deepestAccepted: 127))
    }
}

private final class ParseOutcome: @unchecked Sendable {
    private let lock = NSLock()
    private var error: (any Error)?

    func setError(_ value: (any Error)?) {
        lock.lock()
        defer { lock.unlock() }
        error = value
    }

    func thrownError() -> (any Error)? {
        lock.lock()
        defer { lock.unlock() }
        return error
    }
}

private func errorFromParseOnSmallStack(_ data: Data) -> (any Error)? {
    let outcome = ParseOutcome()
    let finished = DispatchSemaphore(value: 0)
    let thread = Thread {
        do {
            _ = try JSONValue.parse(data)
            outcome.setError(nil)
        } catch {
            outcome.setError(error)
        }
        finished.signal()
    }
    thread.stackSize = 512 * 1024
    thread.start()
    finished.wait()
    return outcome.thrownError()
}
