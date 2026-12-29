// codechi:test zut
import ModelRuntimeKitTestSupport
import Testing

struct ResidentDescriptorCheckTests {
    typealias Evidence = ResidentDescriptorEvidence
    typealias Expected = ResidentDescriptorCheck.Expected
    typealias Failure = ResidentDescriptorCheck.Failure

    private static let key = Evidence.Tensor(name: "keys", scalarType: "float16", shape: [2, 1, 2, 8, 4],
                                             rank: 5, hasDynamicShape: false)
    private static let value = Evidence.Tensor(name: "values", scalarType: "float16", shape: [2, 1, 2, 8, 4],
                                               rank: 5, hasDynamicShape: false)
    private static let tokens = Evidence.Tensor(name: "ids", scalarType: "int32", shape: [1, 4],
                                                rank: 2, hasDynamicShape: false)
    private static let prefill = Evidence.Function(step: "prefill", function: "fill", tokenInput: tokens,
                                                   cacheK: key, cacheV: value)
    private static let decodeInput = Evidence.Tensor(name: "ids", scalarType: "int32", shape: [1, 1],
                                                     rank: 2, hasDynamicShape: false)
    private static let decode = Evidence.Function(step: "decode", function: "next", tokenInput: decodeInput,
                                                  cacheK: key, cacheV: value)
    private static let extend = Evidence.Function(
        step: "extend", function: "append",
        tokenInput: .init(name: "ids", scalarType: "int32", shape: [1, 2], rank: 2, hasDynamicShape: false),
        cacheK: key, cacheV: value)
    private static let single = Evidence(port: "swift", runID: "run-a", functions: [prefill])

    private static let cases: [(Evidence, Result<Expected, any Error>, [Failure])] = [
        (Evidence(port: "swift", runID: "static", functions: [prefill, decode, extend]),
         .success(Expected(prefillToken: [1, 4], extendToken: [1, 2], cache: [2, 1, 2, 8, 4])), []),
        (Evidence(port: "swift", runID: "dynamic", functions: [
            .init(step: "prefill", function: "fill",
                  tokenInput: .init(name: "ids", scalarType: "int32", shape: [1, -1], rank: 2, hasDynamicShape: true),
                  cacheK: key, cacheV: value)
        ]), .success(Expected()), [.dynamicShape(step: "prefill", tensor: "token_input", shape: [1, -1])]),
        (Evidence(port: "swift", runID: "precision", functions: [
            .init(step: "prefill", function: "fill", tokenInput: tokens,
                  cacheK: .init(name: "keys", scalarType: "float32", shape: [2, 1, 2, 8, 4],
                                rank: 5, hasDynamicShape: false), cacheV: value)
        ]), .success(Expected()), [.cacheNotFloat16(step: "prefill", tensor: "cache_k", scalarType: "float32")]),
        (Evidence(port: "swift", runID: "different", functions: [
            prefill,
            .init(step: "decode", function: "next", tokenInput: decodeInput, cacheK: key,
                  cacheV: .init(name: "values", scalarType: "float16", shape: [2, 1, 2, 6, 4],
                                rank: 5, hasDynamicShape: false))
        ]), .success(Expected()), [.cacheMismatch(step: "decode", tensor: "cache_v",
                                           expected: [2, 1, 2, 8, 4], actual: [2, 1, 2, 6, 4])]),
        (single, Result { try Expected.read(environment: [Expected.prefillTokenVariable: "1,8"]) },
         [.shapeMismatch(step: "prefill", tensor: "token_input", expected: [1, 8], actual: [1, 4])]),
        (single, Result { try Expected.read(environment: [:]) }, []),
    ]

    @Test(arguments: cases)
    func failures(evidence: Evidence, expected: Result<Expected, any Error>, failures: [Failure]) throws {
        let target = try expected.get()
        #expect(ResidentDescriptorCheck.failures(evidence, expected: target) == failures)
    }

    @Test func json() throws {
        let json = Self.single.json
        #expect(json["schema"] as? String == "resident-base-descriptor-evidence-v1")
        #expect(json["port"] as? String == "swift")
        #expect(json["run_id"] as? String == "run-a")
        let functions = try #require(json["functions"] as? [[String: Any]])
        #expect(functions.count == 1)
        let function = try #require(functions.first)
        #expect(function["step"] as? String == "prefill")
        #expect(function["function"] as? String == "fill")
        let token = try #require(function["token_input"] as? [String: Any])
        #expect(Set(token.keys) == ["name", "scalar_type", "shape", "rank", "has_dynamic_shape"])
        #expect(token["name"] as? String == "ids")
        #expect(token["scalar_type"] as? String == "int32")
        #expect(token["shape"] as? [Int] == [1, 4])
        #expect(token["rank"] as? Int == 2)
        #expect(token["has_dynamic_shape"] as? Bool == false)
        for (role, name) in [("cache_k", "keys"), ("cache_v", "values")] {
            let cache = try #require(function[role] as? [String: Any])
            #expect(cache["name"] as? String == name)
            #expect(cache["scalar_type"] as? String == "float16")
            #expect(cache["shape"] as? [Int] == [2, 1, 2, 8, 4])
            #expect(cache["rank"] as? Int == 5)
            #expect(cache["has_dynamic_shape"] as? Bool == false)
        }
    }
}
