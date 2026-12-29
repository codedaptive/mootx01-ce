// CommunityLANTests.swift
//
// LAN serving endpoint tests.
//
// Tests the five LAN tools registered through CommunityContractDispatch against
// a real temp directory, a real in-process TCP socket (127.0.0.1:0 for
// sandbox-safety — no real LAN exposure), and a real capture ledger.
//
// Acceptance coverage:
//
//   five LAN tools appear in communityToolList when coordinator is injected
//   LAN tools absent from list when coordinator is nil (gate)
//   fresh coordinator status = stopped (frozen-policy default-off)
//   lan_policy returns correct eligibleCount/ineligibleCount from ledger
//   lan_start returns started{endpoint,authentication:valid} with authority
//   HTTP GET /records with valid token returns eligible record IDs
//   HTTP GET /records/{eligibleID} with valid token returns record
//   HTTP GET /records/{ineligibleID} returns 404 (restricted sensitivity)
//   HTTP GET /records/{ineligibleID} returns 404 (exportEligible=false)
//   HTTP GET /records/{ineligibleID} returns 404 (lanEligible=false)
//   HTTP GET with no token → 401 unauthorized
//   HTTP GET with wrong token → 401 unauthorized
//   Expired credential → lan-credential-expired distinguishable
//   capture new eligible record + refresh_eligibility → visible without restart
//   ineligible-after-policy-change disappears after refresh (counts + HTTP)
//   lan_stop → socket really closed (connection attempt fails)
//   lan_stop leaves the listener fd open until its loop exits, and the loop closes it
//   restart (new coordinator, same layout) → serving NOT restored (status=stopped)
//   lan_start denied without authority → denied{lan-authority-missing}
//   unknown argument fields fail closed (invalidParams thrown)
//   contract shape: every response carries the discriminator field
//   lan_refresh_eligibility → refused when policyForbidsRefresh=true
//
// Transport: 127.0.0.1 with port 0 (OS-assigned) for sandbox safety.
//
// This file holds the suite. Its tests live in the CommunityLANTests+<Behaviour>.swift
// extension files beside it; shared helpers in CommunityLANTestsSupport.swift and httpGET.swift.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Test suite

// The coordinator runs a blocking poll(2) on a dedicated thread per live listener,
// and httpGET blocks the calling pool thread. Serializing this suite keeps at most
// one accept loop alive at a time.
@Suite("CommunityLAN (CORE-08)", .serialized)
struct CommunityLANTests {
}
