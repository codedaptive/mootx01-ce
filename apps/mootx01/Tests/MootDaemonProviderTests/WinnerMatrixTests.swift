import Foundation
import Testing
@testable import MootDaemonProvider

// MARK: - The twelve arbiter states and the deterministic winner rule

@Suite("Deterministic winner matrix (Kong decision 3)")
struct WinnerMatrixTests {

    @Test("the running authenticated compatible lock owner wins regardless of kind, version, registration, or port")
    func winnerInvariance() {
        for kind in [ProviderKind.direct, .bundled] {
            for version in ["0.9.0", "1.0.18", "3.4.5"] {
                for direct in [RegistrationObservation.none, .registered] {
                    for port in [PortObservation.unbound, .verifiedOwner, .unverifiedHolder] {
                        let observation = ArbiterObservation(
                            directRegistration: direct,
                            bundledRegistration: .none,
                            lockClaims: [liveOwner(kind: kind, version: version)],
                            descriptor: .present(instance: ownerInstance, authentication: .authenticated),
                            port: port
                        )
                        let state = ProviderArbiter.arbitrate(observation)
                        #expect(state == .ready(
                            providerKind: kind, instance: ownerInstance,
                            estate: ownerEstate, version: version
                        ), "kind=\(kind) version=\(version) direct=\(direct) port=\(port) → \(state)")
                    }
                }
            }
        }
    }

    @Test("install source is not a priority rule: the bundled owner beats a registered direct mechanism and vice versa")
    func noSourcePriority() {
        let bundledOwner = ArbiterObservation(
            directRegistration: .registered,
            lockClaims: [liveOwner(kind: .bundled)],
            descriptor: .present(instance: ownerInstance, authentication: .authenticated)
        )
        #expect(ProviderArbiter.arbitrate(bundledOwner)
                == .duplicateRegistration(winner: .bundled, instance: ownerInstance)
                || ProviderArbiter.arbitrate(bundledOwner)
                == .ready(providerKind: .bundled, instance: ownerInstance, estate: ownerEstate, version: "1.0.18"))
        // The elected instance is the OWNER's in both encodings.
        switch ProviderArbiter.arbitrate(bundledOwner) {
        case .ready(let kind, let instance, _, _):
            #expect(kind == .bundled && instance == ownerInstance)
        case .duplicateRegistration(let winner, let instance):
            #expect(winner == .bundled && instance == ownerInstance)
        default:
            Issue.record("bundled owner was not elected")
        }
    }

    @Test("port liveness never elects: a squatter cannot make anything ready")
    func portNeverElects() {
        // A verified-looking port with no lock owner elects nothing.
        let squatterOnly = ArbiterObservation(port: .unverifiedHolder)
        #expect(ProviderArbiter.arbitrate(squatterOnly) == .conflicted(.unverifiedPortHolder))
        // And an unverified holder does not strip an authenticated owner of
        // its win.
        let ownerWithSquatterPort = ArbiterObservation(
            lockClaims: [liveOwner()],
            descriptor: .present(instance: ownerInstance, authentication: .authenticated),
            port: .unverifiedHolder
        )
        #expect(ProviderArbiter.arbitrate(ownerWithSquatterPort)
                == .ready(providerKind: .direct, instance: ownerInstance, estate: ownerEstate, version: "1.0.18"))
    }

    @Test("arbitration is a pure function: identical observations always agree")
    func pure() {
        let observation = ArbiterObservation(
            directRegistration: .registered,
            bundledRegistration: .registered,
            lockClaims: [liveOwner(kind: .bundled)],
            descriptor: .present(instance: ownerInstance, authentication: .authenticated),
            port: .verifiedOwner
        )
        let first = ProviderArbiter.arbitrate(observation)
        for _ in 0..<100 {
            #expect(ProviderArbiter.arbitrate(observation) == first)
        }
    }
}
