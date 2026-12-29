// AriaV2CallChainTests+DuplicateRegistration.swift: duplicate concern names and hook positions are rejected at registration.
import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire

extension AriaV2CallChainTests {
    // MARK: 12

    @Test func duplicateConcernNamesAreRejectedAtRegistration() throws {
        #expect(
            throws: AriaV2CallChainError.duplicateConcernName("shared-name"),
            "Expected duplicateConcernName error"
        ) {
            try AriaV2CallChain(registrations: [
                AriaV2ChainRegistration(concernName: "shared-name"),
                AriaV2ChainRegistration(concernName: "shared-name")
            ])
        }
    }

    // MARK: 13

    @Test func duplicateIngressPositionsAreRejectedAtRegistration() throws {
        #expect(
            throws: AriaV2CallChainError.duplicateIngressPosition(10),
            "Expected duplicateIngressPosition error"
        ) {
            try AriaV2CallChain(registrations: [
                AriaV2ChainRegistration(
                    concernName: "concern-a",
                    ingress: (position: 10, hook: { _, args in (args, nil) })
                ),
                AriaV2ChainRegistration(
                    concernName: "concern-b",
                    ingress: (position: 10, hook: { _, args in (args, nil) })
                )
            ])
        }
    }

    // MARK: 14

    @Test func duplicateEgressPositionsAreRejectedAtRegistration() throws {
        #expect(
            throws: AriaV2CallChainError.duplicateEgressPosition(10),
            "Expected duplicateEgressPosition error"
        ) {
            try AriaV2CallChain(registrations: [
                AriaV2ChainRegistration(
                    concernName: "concern-a",
                    egress: (position: 10, hook: .transform({ _, r, _ in r }))
                ),
                AriaV2ChainRegistration(
                    concernName: "concern-b",
                    egress: (position: 10, hook: .transform({ _, r, _ in r }))
                )
            ])
        }
    }

    // MARK: 15

    // Each phase has its own position space. A collision within the transform
    // phase is caught at chain construction, the same way ingress and egress
    // collisions are caught.
    @Test func duplicateTransformPositionsAreRejectedAtRegistration() throws {
        #expect(
            throws: AriaV2CallChainError.duplicateTransformPosition(10),
            "Expected duplicateTransformPosition error"
        ) {
            try AriaV2CallChain(registrations: [
                AriaV2ChainRegistration(
                    concernName: "concern-a",
                    transform: (position: 10, hook: { _, args in args })
                ),
                AriaV2ChainRegistration(
                    concernName: "concern-b",
                    transform: (position: 10, hook: { _, args in args })
                )
            ])
        }
    }
}
