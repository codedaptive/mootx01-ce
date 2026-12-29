import MootProductIdentity
import OSLog

/// The Merkle rollup's log, shared by the per-level rollups
/// (`Estate+MerkleRollupLevels.swift`) and the full recompute
/// (`Estate+RecomputeAllMerkleRoots.swift`).
let rollupLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "LocusKit.MerkleRollup")
