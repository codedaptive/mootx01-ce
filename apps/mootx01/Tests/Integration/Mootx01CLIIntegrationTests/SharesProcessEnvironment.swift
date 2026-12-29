// SharesProcessEnvironment.swift
//
// A recursive Swift Testing trait that runs each test case inside
// `ProcessEnvironmentGate.shared`, so it never runs while the drain test holds the
// process environment (ProcessEnvironmentGate.swift says which suites carry it and why).
// Its trait spelling is in SharesProcessEnvironment+Trait.swift.

import Testing

struct SharesProcessEnvironment: SuiteTrait, TestTrait, TestScoping {
    var isRecursive: Bool { true }

    func provideScope(
        for test: Test, testCase: Test.Case?, performing function: @Sendable () async throws -> Void
    ) async throws {
        guard testCase != nil else { return try await function() }
        try await ProcessEnvironmentGate.shared { try await function() }
    }
}
