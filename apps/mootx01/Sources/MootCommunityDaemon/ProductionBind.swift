// ProductionBind.swift
// The production bind authority over the pre-bound port (macOS with Security only).

import MootDaemonProvider

#if canImport(Security)
/// Production bind authority: reports the already-reserved fd/port pair.
///
/// `ProductionBind.bindLoopback` does NOT bind a new socket — the fd was
/// already bound by the pre-bind step. It just returns the reserved port as
/// the `BindProof` so `DaemonProvider.activate` can embed it in the
/// published descriptor.
///
/// Why: `DaemonProvider.activate` drives the full activation pipeline
/// (eligibility → root → hygiene → lock → K_install → generations →
/// estate.openEstate → bind.bindLoopback → publish descriptor). We want
/// the descriptor to name the port we ACTUALLY hold, not a new port.
struct ProductionBind: BindAuthority {
    let reservedFD: Int32
    let reservedPort: UInt16

    func bindLoopback() async throws -> BindProof {
        // The socket is already bound; just surface the reserved port.
        return BindProof(host: "127.0.0.1", port: reservedPort)
    }
}
#endif
