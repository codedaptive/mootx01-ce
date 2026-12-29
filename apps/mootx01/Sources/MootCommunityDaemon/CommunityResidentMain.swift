// CommunityResidentMain.swift
// The production community-daemon resident run loop.
//
// This module is the COMPOSITION ROOT for the community-edition daemon.
// It owns the construction of every production authority and injects them
// into the substrate. No fake-success paths exist here — a production
// Keychain root, a real estate, a real bind, a real dispatcher.
//
// The shell (mootx01-daemon/main.swift) passes `CommunityResidentMain.run`
// as the `residentActivate` closure to `DaemonShellMain.run`. The shell
// stays thin; substance lives here. MootDaemonProvider never imports this
// module (the dependency arrow is one-way: here → MootDaemonProvider, not
// the reverse).
//
// ORDERING (avoids the TOCTOU race between port reservation and descriptor
// publication):
//   0. Refuse a frozen estate posture (MOOTX01_FROZEN=1) before anything binds or
//      opens: the resident's background workers write, so it never serves frozen
//      (FrozenResidentRefusal). The refusal goes to stderr, exit 1.
//   1. Pre-bind the TCP socket with a MINIMAL HTTPServer (port 4242).
//      This reserves the port BEFORE activation starts, so the descriptor
//      publication step names a port that is already ours.
//   2. Activate DaemonProvider with PRODUCTION authorities.
//   3. Extract live UUIDs from the activation result.
//   4. Construct the REAL dispatcher + auth server via makeCommunityDispatch
//      (the shared composition function, also used by the contract-test host
//      binary — mootx01-daemon-contract-host — so the harness certifies
//      exactly the composition production runs), and the manager lane's
//      password gate over the verifier file in the daemon state directory.
//      No HTTPServer is built here.
//   5. Create the runner Task calling AriaResident.runResidentDaemon with the
//      serve closure from residentServe, then install the SIGTERM handler,
//      which cancels that Task.
//   6. Wait for the runner Task. The runner starts the estate hosts, then
//      calls the serve closure with the host roster; the closure first
//      installs the gate liveness exit (ResidentLivenessExit: a request gate
//      that stays full with no request completing past its bound writes a
//      last-exit report line to stdout, removes manager-lane.port and exits
//      75, so launchd restarts the daemon), then starts the manager lane
//      listener over the roster (its own loopback port, published in
//      manager-lane.port; a failure to start leaves the lane unavailable and
//      4242 serving), builds the HTTPServer over the roster (estateHosts +
//      estateKit, so the first-party hosted-estates method answers the roster
//      the runner started; the gate is its manager setup window opener) and
//      calls serve(withFD:) on the listener pre-bound in step 1. The accept
//      loop runs on a dedicated thread; this function parks in the await
//      until cancelled, then closes the fd and waits for the accept thread to
//      exit before returning (cooperative shutdown: provider.shutdown runs
//      strictly after the last accept call). The manager lane listener stops
//      when serve returns.
//
// Guard: macOS + Security framework only. Linux builds of the package
// compile CommunityResidentMain+runProduction.swift but its `#if canImport(Security)`
// guard means the function body is absent on Linux — a non-frozen start returns exit 4
// (residentUnavailable); a frozen start is refused with exit 1 first (step 0).
//
// CONTRACT-TEST HOST
// Headless contract tests run in the dedicated executable target
// mootx01-daemon-contract-host. The production mootx01-daemon binary contains NO
// env-var branches that skip activate / provider lock / Keychain custody. The
// contract host reads its MOOT_CONTRACT_TEST_* environment only in a debug build;
// a release build of it exits 1 before reading any. The ContractDaemonHarness
// spawns the debug build of mootx01-daemon-contract-host, not mootx01-daemon.
//
// SHARED COMPOSITION:
// makeCommunityDispatch(host:layoutURL:state:) constructs
// all six coordinator families and returns a fully-wired CommunityContractDispatch.
// It is called by runProduction (production layout + Keychain key provider, AFTER
// activation) and by mootx01-daemon-contract-host (temp layout + plaintext keys).
// This guarantees the harness exercises exactly the production composition.
//
// makeResidentServer(...) builds the HTTPServer over a host roster. runProduction
// reaches it only through residentServe, inside runResidentDaemon's serve closure, so
// the server is built over the roster the runner started. mootx01-daemon-contract-host
// calls it directly with an empty roster, because it never runs
// AriaResident.runResidentDaemon and so has no host roster (its CommunityEstateHost is
// not a rostered host), and with no manager setup window opener. The first-party
// hosted-estates method therefore answers its sealed "Hosted estates unavailable"
// error, and the contract host opens no manager lane.

import Foundation
import AriaResident
import AriaMCP
import MootDaemonProvider
import MootProductIdentity
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite
import LocusKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
#if canImport(Security)
import Security
#endif

/// The community-edition production resident run loop.
///
/// Injected into `DaemonShellMain.run(arguments:residentActivate:)` by
/// `mootx01-daemon/main.swift`. Returns only when the process is about
/// to exit (SIGTERM received or activation failed).
public enum CommunityResidentMain {

    /// Stable MCP identity consumed by signed Community/Pro clients during
    /// their authenticated readiness handshake.
    public static let dispatcherServerName = "ARIA_MCP"
}
