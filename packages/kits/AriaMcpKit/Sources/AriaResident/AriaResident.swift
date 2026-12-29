// AriaResident.swift
import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import Synchronization
import VaultKit

/// The resident-daemon composition layer.
///
/// Both the product binary (`mootx01 serve`, resident mode) and the dev/reference
/// build (`aria-mcp`) run the SAME resident wiring through this one entry point —
/// so there is a single implementation, not two that drift. It sits ABOVE the
/// telemetry-free JSON-RPC core (`AriaMCP`): `HTTPServer` and `AutonomicGovernor`
/// stay in the core; their *composition with telemetry* lives here. This keeps
/// `AriaMCP` free of ObserverSink/IntellectusLib — the `AriaMCP` target
/// declares no telemetry dependency, so the build itself is the guard (an
/// `import ObserverSink` there would not compile).
///
/// The runner does NOT call `exit()`. It reads no environment directly: the
/// telemetry install and the monitoring gate call `installManagerTelemetry` and
/// `Observer.shouldEnable`, whose `env:` defaults read the process environment.
/// Callers resolve storage, open the estate, parse env into a `ResidentConfig`
/// (using the shared parsers in `AriaResident+EnvParsers.swift` so the knobs behave identically across
/// binaries), and decide process lifecycle. The runner throws on failure.
public enum AriaResident {}
