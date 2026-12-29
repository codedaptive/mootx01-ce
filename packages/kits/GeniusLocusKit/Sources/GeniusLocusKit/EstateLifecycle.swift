import Foundation
import IntellectusLib
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

// EstateLifecycle.swift — Composition-aware estate provisioning and lifecycle.
//
// The GLK-owned estate creation path (`provision`) and the coordinated
// lifecycle verbs (`quiesce`, `drain`, `destroy`, `mountState`), each in its
// own `GeniusLocusKit+<verb>.swift` beside the wiring seams (`seedDefaultWings`,
// `wireSubstores`, `wireGLKSubstores`). This file holds this overview.
//
// Design contract:
//   - `provision` is the GLK-owned create + open + wire path. It calls
//     LocusKit.Estate.create, then `open`, then wires the sub-stores the
//     requested kind requires. Returns the same `EstateHandle` as `open`.
//   - The `open(storage:owner:)` + `registerCorpus` + `registerVectorStore` path is
//     a separate entry point; provision does not change it.
//   - `quiesce` and `drain` update the mount state. They do not close the estate.
//     `destroy` closes the estate and tears down all sub-stores (VectorStore
//     + Corpus recall index). The caller supplies the backing storage to destroy.
//   - `mountState(for:)` is the read surface the admin plane uses to drive the
//     Estates view lifecycle badges.
//
// Sub-store lifecycle contract (GENIUSLOCUSKIT_SPEC § PROVISION, EstateKind):
//   - GLK kind (.glk)        → LocusKit + VectorStore + Corpus wired
//   - CorpusOnly kind        → LocusKit + Corpus wired (no standalone VectorStore registration)
//   - LocusOnly kind         → LocusKit only (no Corpus, no VectorStore)
//
// "Never an orphan DB": GLK provisions every sub-store it wires; destroy tears
// them all down so no backing data persists after a destroy call.
