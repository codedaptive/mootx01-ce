// FDCReadiness.swift
//
// The FDC classifier's first touch, run off the Swift cooperative pool once
// per process, at the first estate open.
//
// LatticeLib's FDC bundle is a process-wide lazy `static let`: the first read
// decodes the bundled lexicon, frame and signatures and builds the FDCMatcher.
// That build is synchronous and takes seconds, far longer on a loaded
// machine. Every other thread that reads the bundle while it runs
// blocks inside `swift_once` until it ends. GLK reaches it only through
// EideticLib, and `EideticLib.warm()` is the call that pays it: it builds the
// bundle and loads the word-class table the tagger reads.
//
// Two costs follow from a cold bundle. The first capture of unclassified
// content (anchor "000") pays the whole load inside the request. And GLK
// reaches FDC from actor-isolated async code (capture and captureBatch
// classification, the SSC-facts write that seedDefaultWings runs on every
// provision, EnrichmentStage); those calls run on the cooperative pool, which
// has one thread per core. When enough concurrent callers hit the cold bundle,
// every pool thread is parked in `swift_once` and no async work in the process
// makes progress: an encode drain cannot reply the job it claimed, and every
// progress-bounded wait (QueueKit `awaitDrain`, the `reindexMissing` stall
// window) sees its wall-clock deadline pass with no progress and fails on wake.
//
// `OffPoolOnceLoader` runs `EideticLib.warm()` on a dedicated Dispatch queue
// (GCD threads are not cooperative-pool threads) and lets callers `await` it,
// so a caller that arrives while the load runs SUSPENDS and frees its pool
// thread. `GeniusLocusKit.open`, the single funnel every provision, open
// and hydrate passes through, awaits `GeniusLocusKit.fdcReadiness` before the
// estate is registered, so the first capture finds the bundle built and no GLK
// path reaches a cold bundle on the pool.
//
// Missing FDC artifacts fail loud at the first estate open: `warm()` calls
// `fatalError` when the bundled artifacts did not load, and nothing checks
// availability before it.
//
// `OffPoolOnceLoader` sits beside this file in `OffPoolOnceLoader.swift`.

import Foundation
import EideticLib
import MootProductIdentity

extension GeniusLocusKit {

    /// The process-wide FDC readiness gate. Its load is `EideticLib.warm()`,
    /// which builds LatticeLib's lazy FDC bundle and loads the word-class
    /// table, and terminates the process if the bundled artifacts are
    /// missing. Process-wide because the bundle is process-wide: one build
    /// serves every kit instance.
    static let fdcReadiness = OffPoolOnceLoader(
        label: "\(MootProductIdentity.Logging.subsystem).GeniusLocusKit.fdc-readiness"
    ) {
        EideticLib.warm()
    }
}
