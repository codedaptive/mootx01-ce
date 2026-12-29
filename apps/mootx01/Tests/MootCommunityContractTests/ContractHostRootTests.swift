// ContractHostRootTests.swift
//
// The contract-test host's root gate. The rows prove the decision for a given
// flag: refused when the flag is false; the 32-byte root decoded from
// MOOT_CONTRACT_TEST_AUTH_ROOT_HEX when it is true. flagFollowsTheBuildConfiguration
// proves the flag follows the build configuration in the configuration the tests
// run in; a release-configuration run of the host is the only proof of the
// release side.

import Testing
@testable import mootx01_daemon_contract_host

struct ContractHostRootTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let accepts: Bool
        let expected: Result<[UInt8], ContractHostRoot.Refusal>
        var testDescription: String { name }
    }

    static let environment = [
        "MOOT_CONTRACT_TEST_AUTH_ROOT_HEX": "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
    ]

    static let rows: [Row] = [
        Row(name: "release build refuses", accepts: false, expected: .failure(.releaseBuild)),
        Row(
            name: "debug build decodes the root",
            accepts: true,
            expected: .success([
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
                0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
                0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
                0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
            ])
        ),
    ]

    @Test(arguments: rows)
    func resolve(row: Row) {
        let result = ContractHostRoot.resolve(
            environment: Self.environment,
            buildAcceptsEnvironmentRoot: row.accepts
        )
        #expect(result == row.expected)
    }

    @Test func flagFollowsTheBuildConfiguration() {
        var debugAssertions = false
        assert({ debugAssertions = true; return true }())
        #expect(ContractHostRoot.buildAcceptsEnvironmentRoot == debugAssertions)
    }
}
