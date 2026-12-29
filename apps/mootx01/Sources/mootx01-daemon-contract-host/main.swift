// mootx01-daemon-contract-host/main.swift
//
// DEDICATED HEADLESS CONTRACT-TEST HOST
//
// This binary is the ONLY place in the mootx01 product that runs the headless
// contract-test path. It is spawned by ContractDaemonHarness and exercises the
// same coordinator composition that the production mootx01-daemon runs via the
// shared CommunityResidentMain.makeCommunityDispatch function.
//
// The production mootx01-daemon binary contains NO env-var branches that skip
// DaemonProvider.activate() / provider lock / Keychain custody. This target is
// the only place env-var overrides live, and only in its debug build: a release
// build is built and runs, but refuses at start and exits 1 (ContractHostRoot).
//
// CONTRACT-TEST ENVIRONMENT VARIABLES:
//   MOOT_CONTRACT_TEST_ESTATE_DIR    — temp directory for estate files + descriptor.
//   MOOT_CONTRACT_TEST_AUTH_ROOT_HEX — 64-char hex encoding of the 32-byte test root;
//                                      read only in a debug build (ContractHostRoot).
//   MOOT_CONTRACT_TEST_HTTP_PORT     — requested bind port (0 = OS-assigned, default).
//   MOOT_CONTRACT_TEST_GATE_LIVENESS_MARKER — when set in a debug build, runs
//       GateLivenessProbe instead: stalls a gate past its bound so the production
//       liveness exit removes this marker file and ends the process with exit 75.
//       Checked before anything else; a release build never reads it.
//
// The headless path:
//   1. Resolves the test root through ContractHostRoot: a release build refuses
//      with exit 1 without evaluating the environment; a debug build reads it. Then
//      reads the other env vars; refuses with exit 1 on missing/malformed values.
//   2. Binds to the requested port (0 → OS picks a free port).
//   3. Constructs a FirstPartyDescriptor with the actual bound port and writes it
//      to estateDir/daemon-descriptor.v2.json via DescriptorPublisher.encode()
//      (publish() enforces port 4242 and cannot be used for dynamic-port tests).
//   4. Calls CommunityResidentMain.makeCommunityDispatch with plaintext key provider
//      and slow poll intervals — the SAME composition function production uses,
//      so the harness certifies production coordinator wiring.
//   5. Builds a FirstPartyAuthServer through AriaMCP's DEBUG-only test-root entry
//      (FirstPartyAuthServer(testRoot:), no Keychain) and an ARIA_MCPDispatcher
//      backed by the community dispatch.
//   6. Installs a SIGTERM handler and serves until signalled.
//      serve(withFD:) shuts down cooperatively and waits for the accept thread
//      before returning — so the process exits cleanly on SIGTERM.

import Foundation

// MARK: - Entry point

// Swift @main is unavailable in top-level files; use the conventional
// top-level async runner instead (swift-argument-parser style but without
// the framework dependency — this binary has a single implicit mode).
let exitCode = await runContractHost()
exit(exitCode)
